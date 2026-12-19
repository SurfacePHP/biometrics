mod abi;

use serde_json::{json, Value};
use std::{
    sync::{
        mpsc::{self, Receiver, TryRecvError},
        Mutex,
    },
    time::Instant,
};
type Reply = Result<Value, String>;
struct Job {
    id: String,
    start: Instant,
    rx: Receiver<Reply>,
}
static JOB: Mutex<Option<Job>> = Mutex::new(None);
fn dispatch(op: &str, p: &Value) -> Reply {
    let mut slot = JOB.lock().map_err(|_| "worker unavailable")?;
    if op == "poll" {
        let job = slot
            .as_ref()
            .filter(|j| p["request"] == j.id)
            .ok_or("unknown request")?;
        let result = match job.rx.try_recv() {
            Ok(v) => v.map(|v| json!({"done":true,"value":v})),
            Err(TryRecvError::Empty) if job.start.elapsed().as_secs() < 600 => {
                return Ok(json!({"done":false}))
            }
            _ => Err("worker interrupted or timed out".into()),
        };
        *slot = None;
        return result;
    }
    if slot
        .as_ref()
        .is_some_and(|j| j.start.elapsed().as_secs() < 600)
    {
        return Err("busy".into());
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        .to_string();
    let (tx, rx) = mpsc::channel();
    let op = op.to_owned();
    let p = p.clone();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = tx.send(perform(&op, &p).map_err(|e| e.to_string()));
        })
        .map_err(|_| "cannot spawn worker")?;
    *slot = Some(Job {
        id: id.clone(),
        rx,
        start: Instant::now(),
    });
    Ok(json!({"request":id}))
}
type Outcome<T = Value> = Result<T, Box<dyn std::error::Error>>;

#[cfg(target_os = "linux")]
fn perform(op: &str, _: &Value) -> Outcome {
    use dbus::{blocking::Connection, message::MatchRule};
    use std::{sync::Arc, time::Duration};
    let bus = Connection::new_system()?;
    let proxy = |path: dbus::Path<'static>| {
        bus.with_proxy("net.reactivated.Fprint", path, Duration::from_secs(5))
    };
    let manager = proxy("/net/reactivated/Fprint/Manager".into());
    let interface = "net.reactivated.Fprint.Device";
    let path: Result<(dbus::Path<'static>,), _> =
        manager.method_call("net.reactivated.Fprint.Manager", "GetDefaultDevice", ());
    if op == "isAvailable" && path.is_err() {
        return Ok(json!(false));
    }
    let path = path?.0;
    let device = proxy(path.clone());
    let fingers: Result<(Vec<String>,), _> =
        device.method_call(interface, "ListEnrolledFingers", ("",));
    if op == "isAvailable" {
        return Ok(json!(fingers.is_ok_and(|v| !v.0.is_empty())));
    }
    if op != "authenticate" {
        return Err("invalid operation".into());
    }
    if fingers?.0.is_empty() {
        return Err("no enrolled fingerprint".into());
    }
    if !std::process::Command::new("zenity")
        .args([
            "--question",
            "--text=Authenticate with your fingerprint? Touch the reader after confirming.",
        ])
        .status()?
        .success()
    {
        return Ok(json!(false));
    }
    let owner = bus.with_proxy(
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        Duration::from_secs(5),
    );
    let (sender,): (String,) = owner.method_call(
        "org.freedesktop.DBus",
        "GetNameOwner",
        ("net.reactivated.Fprint",),
    )?;
    let device = bus.with_proxy(sender.clone(), path.clone(), Duration::from_secs(5));
    let result = Arc::new(Mutex::new(None));
    let out = result.clone();
    let mut rule = MatchRule::new_signal(interface, "VerifyStatus")
        .with_path(path)
        .with_sender(sender.clone());
    rule.strict_sender = true;
    bus.add_match(rule, move |(status, done): (String, bool), _, msg| {
        if done && msg.sender().is_some_and(|s| s.to_string() == sender) {
            *out.lock().unwrap() = Some(status == "verify-match");
        }
        true
    })?;
    let _: () = device.method_call(interface, "Claim", ("",))?;
    let _: () = device.method_call(interface, "VerifyStart", ("any",))?;
    let start = Instant::now();
    while start.elapsed().as_secs() < 30 && result.lock().unwrap().is_none() {
        bus.process(Duration::from_millis(200))?;
    }
    let _: () = device.method_call(interface, "VerifyStop", ())?;
    let _: () = device.method_call(interface, "Release", ())?;
    let matched = result.lock().unwrap().unwrap_or(false);
    Ok(json!(matched))
}
#[cfg(windows)]
fn perform(op: &str, _: &Value) -> Outcome {
    use windows::Win32::{Devices::BiometricFramework::*, Foundation::HANDLE, Security::*};
    let mut identity = WINBIO_IDENTITY::default();
    unsafe {
        let mut data = [0usize; 128];
        let mut needed = 0;
        GetTokenInformation(
            HANDLE(-4isize as *mut _),
            TokenUser,
            Some(data.as_mut_ptr().cast()),
            std::mem::size_of_val(&data) as u32,
            &mut needed,
        )?;
        let sid = (*data.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        identity.Type = 3; // WINBIO_ID_TYPE_SID
        let account = &mut identity.Value.AccountSid;
        account.Size = GetLengthSid(sid);
        if account.Size as usize > account.Data.len() {
            return Err("invalid account SID".into());
        }
        CopySid(account.Size, PSID(account.Data.as_mut_ptr().cast()), sid)?;
        let factor = 8; // WINBIO_TYPE_FINGERPRINT
        let session = WinBioOpenSession(
            factor,
            WINBIO_POOL_SYSTEM,
            0,
            None,
            Some(1usize as *const _),
        );
        if session.is_err() && op == "isAvailable" {
            return Ok(json!(false));
        }
        let session = session?;
        struct Guard(u32);
        impl Drop for Guard {
            fn drop(&mut self) {
                unsafe {
                    let _ = WinBioCloseSession(self.0);
                }
            }
        }
        let _guard = Guard(session);
        if op == "isAvailable" {
            let mut units = std::ptr::null_mut();
            let mut count = 0;
            WinBioEnumBiometricUnits(factor, &mut units, &mut count)?;
            let mut enrolled = false;
            for index in 0..count {
                let mut fingers = std::ptr::null_mut();
                let mut total = 0;
                if WinBioEnumEnrollments(
                    session,
                    (*units.add(index)).UnitId,
                    &identity,
                    &mut fingers,
                    Some(&mut total),
                )
                .is_ok()
                {
                    enrolled |= total > 0;
                    if !fingers.is_null() {
                        let _ = WinBioFree(fingers.cast());
                    }
                }
            }
            if !units.is_null() {
                let _ = WinBioFree(units.cast());
            }
            return Ok(json!(enrolled));
        }
        if op != "authenticate" {
            return Err("invalid operation".into());
        }
        let (tx, rx) = mpsc::channel::<()>();
        let timer = std::thread::spawn(move || {
            if rx.recv_timeout(std::time::Duration::from_secs(30)).is_err() {
                let _ = WinBioCancel(session);
            }
        });
        let mut matched = 0;
        let status = WinBioVerify(session, &identity, 255, None, Some(&mut matched), None);
        let _ = tx.send(());
        let _ = timer.join();
        Ok(json!(status.is_ok() && matched == 1))
    }
}
