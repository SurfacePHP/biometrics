# SurfacePHP Biometrics

Optional MIT-licensed Android biometric authentication plugin.
Install with `composer require surfacephp/biometrics`.

```php
use Surface\Biometrics\Biometrics;

Biometrics::isAvailable()->then(function (bool $available): void {
    // Enable or disable the biometric authentication control.
});

// Call in an authentication button's action.
Biometrics::authenticate('Unlock')->then(
    function (bool $authenticated): void {
        // True means verified; false means the user cancelled.
    },
    function (Throwable $error): void {
        // Handle lockout or other errors.
    }
);
```

Both methods return `Surface\NativeRequest`. Use `then()` in an app event loop,
or `poll()` followed by `result()` once the request completes.

| Method | Operation | Successful result |
| --- | --- | --- |
| `isAvailable()` | `isAvailable` | Boolean indicating strong biometric authentication can currently be used |
| `authenticate(string $title = 'Authenticate')` | `authenticate` | `true` upon system authentication success, `false` on cancellation |

Android 13+ is supported. The app declares `android.permission.USE_BIOMETRIC`
and uses the Android platform biometric prompt with strong biometrics only.
No PIN, password or weak biometric fallback is offered. Unrecognized attempts
can be retried in the system prompt; cancellation resolves to `false`, while
terminal failures, lockout and unavailable biometrics resolve as errors. Only one authentication can be
pending. Pending requests do not survive app process death. No biometric data
is collected or returned, and no cryptographic key operation or server identity
verification is provided. Other platforms are unsupported.

## Development

Run `composer test` after installing dependencies. Java sources compile against
Android SDK 36 and the SurfacePHP Android `SurfacePlugin` interface.
