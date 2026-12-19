<p align="center">
  <a href="https://github.com/SurfacePHP/surface"><img src="docs/banner.svg" alt="SurfacePHP Biometrics" width="100%"></a>
</p>

<p align="center"><strong>Ask the system to verify the user before unlocking a private screen.</strong></p>

<p align="center">
  <a href="https://packagist.org/packages/surfacephp/biometrics"><img alt="Packagist downloads" src="https://img.shields.io/packagist/dt/surfacephp/biometrics?style=flat-square&amp;logo=packagist"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#usage">Usage</a> ·
  <a href="src/Biometrics.php">PHP API</a> ·
  <a href="https://github.com/SurfacePHP/surface/blob/main/docs/plugins.md">Plugin guide</a> ·
  <a href="LICENSE">MIT</a> ·
  <a href="#sponsors">Sponsors</a>
</p>

## Installation

```sh
composer require surfacephp/biometrics
```

Rebuild your app. [Platform support](https://github.com/SurfacePHP/surface/blob/main/docs/plugin-platforms.md)

## Usage

From an Unlock button, distinguish cancellation from a failed request:

```php
use Surface\Biometrics\Biometrics;

Biometrics::authenticate('Unlock notes')->then(
    fn (bool $ok) => print $ok ? 'Verified' : 'Cancelled',
    fn (Throwable $error) => error_log($error->getMessage()),
);
```

<details>
<summary>API notes and limitations</summary>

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
verification is provided.

### Development

Run `composer test` after installing dependencies. Java sources compile against
Android SDK 36 and the SurfacePHP Android `SurfacePlugin` interface.

</details>

## Sponsors

**Fully funded by [Layeron](https://layeron.dev).** · [Open Collective](https://opencollective.com/surfacephp) · [Become a sponsor](https://github.com/SurfacePHP/surface#sponsors)


## Desktop support

Desktop fingerprint only. Linux requires fprintd, D-Bus development headers, Zenity and an enrolled finger. Windows requires a reader allowing Windows Biometric Framework system pool access. Show a touch-reader prompt in your UI before authenticate. 30 second timeout. No PIN fallback. Sensor strength varies and is not certified by the plugin; do not rely on this as a hardware-backed security boundary.
