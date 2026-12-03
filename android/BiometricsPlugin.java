package dev.surfacephp.plugins.biometrics;

import android.app.Activity;
import android.hardware.biometrics.BiometricManager;
import android.hardware.biometrics.BiometricPrompt;
import android.os.CancellationSignal;
import dev.surfacephp.app.SurfacePlugin;
import java.util.function.Consumer;
import org.json.JSONException;
import org.json.JSONObject;

public final class BiometricsPlugin implements SurfacePlugin {
    private static final int AUTHENTICATORS = BiometricManager.Authenticators.BIOMETRIC_STRONG;
    private CancellationSignal pending;

    @Override
    public void call(Activity activity, String operation, JSONObject payload,
                     Consumer<JSONObject> complete) {
        BiometricManager manager = activity.getSystemService(BiometricManager.class);
        switch (operation) {
            case "isAvailable":
                complete.accept(success(available(manager)));
                return;
            case "authenticate":
                if (pending != null) {
                    complete.accept(error("Biometric authentication is already pending"));
                    return;
                }
                if (!available(manager)) {
                    complete.accept(error("Strong biometric authentication is unavailable"));
                    return;
                }
                authenticate(activity, payload, complete);
                return;
            default:
                complete.accept(error("Unknown biometrics operation: " + operation));
        }
    }

    private boolean available(BiometricManager manager) {
        return manager != null
            && manager.canAuthenticate(AUTHENTICATORS) == BiometricManager.BIOMETRIC_SUCCESS;
    }

    private void authenticate(Activity activity, JSONObject payload, Consumer<JSONObject> complete) {
        CancellationSignal signal = new CancellationSignal();
        pending = signal;
        try {
            BiometricPrompt prompt = new BiometricPrompt.Builder(activity)
                .setTitle(payload.optString("title", "Authenticate"))
                .setAllowedAuthenticators(AUTHENTICATORS)
                .setNegativeButton("Cancel", activity.getMainExecutor(), (dialog, which) -> {
                    finish(signal, complete, success(false));
                    signal.cancel();
                })
                .build();
            prompt.authenticate(signal, activity.getMainExecutor(),
                new BiometricPrompt.AuthenticationCallback() {
                    @Override
                    public void onAuthenticationSucceeded(BiometricPrompt.AuthenticationResult result) {
                        finish(signal, complete, success(true));
                    }

                    @Override
                    public void onAuthenticationError(int code, CharSequence message) {
                        if (code == BiometricPrompt.BIOMETRIC_ERROR_USER_CANCELED
                                || code == BiometricPrompt.BIOMETRIC_ERROR_CANCELED) {
                            finish(signal, complete, success(false));
                            return;
                        }
                        finish(signal, complete, error("Biometric authentication failed (" + code + "): " + message));
                    }
                });
        } catch (RuntimeException exception) {
            finish(signal, complete, error("Cannot open biometric authentication"));
            signal.cancel();
        }
    }

    private void finish(CancellationSignal signal, Consumer<JSONObject> complete, JSONObject response) {
        if (pending != signal) return;
        pending = null;
        complete.accept(response);
    }

    private static JSONObject success(Object value) {
        return envelope(true, "value", value);
    }

    private static JSONObject error(String message) {
        return envelope(false, "error", message);
    }

    private static JSONObject envelope(boolean ok, String key, Object value) {
        try {
            return new JSONObject().put("ok", ok).put(key, value);
        } catch (JSONException exception) {
            throw new IllegalStateException(exception);
        }
    }
}
