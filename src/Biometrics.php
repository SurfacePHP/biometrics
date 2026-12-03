<?php

declare(strict_types=1);

namespace Surface\Biometrics;

use Surface\Native;
use Surface\NativeRequest;

final class Biometrics
{
    /** Request resolving to whether strong biometric authentication is available. */
    public static function isAvailable(): NativeRequest
    {
        return Native::request('biometrics', 'isAvailable');
    }

    /** Request resolving to true after authentication, or false if cancelled. */
    public static function authenticate(string $title = 'Authenticate'): NativeRequest
    {
        return Native::request('biometrics', 'authenticate', ['title' => $title]);
    }
}
