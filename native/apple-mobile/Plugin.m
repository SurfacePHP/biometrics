#import "SurfaceApplePlugin.h"
#if TARGET_OS_IOS
#import <LocalAuthentication/LocalAuthentication.h>
#endif

SURFACE_APPLE_PLUGIN(biometrics, ^(NSString *op, NSDictionary *args, SurfaceCompletion done) {
#if TARGET_OS_IOS
    LAContext *context = [LAContext new];
    NSError *error = nil;
    BOOL available = [context canEvaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics error:&error];
    if ([op isEqualToString:@"isAvailable"]) { done(@(available), nil); return; }
    NSString *title = args[@"title"];
    if (![op isEqualToString:@"authenticate"] || ![title isKindOfClass:NSString.class] || !title.length) {
        done(nil, @"Invalid biometric operation"); return;
    }
    if (!available) { done(nil, error.localizedDescription ?: @"Biometrics unavailable"); return; }
    if (context.biometryType == LABiometryTypeFaceID && ![NSBundle.mainBundle objectForInfoDictionaryKey:@"NSFaceIDUsageDescription"]) {
        done(nil, @"NSFaceIDUsageDescription is required"); return;
    }
    context.localizedFallbackTitle = @"";
    [context evaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics localizedReason:title reply:^(BOOL success, NSError *failure) {
        [context invalidate];
        if (success) done(@YES, nil);
        else if (failure.code == LAErrorUserCancel || failure.code == LAErrorSystemCancel || failure.code == LAErrorAppCancel) done(@NO, nil);
        else done(nil, failure.localizedDescription ?: @"Biometric authentication failed");
    }];
#else
    if ([op isEqualToString:@"isAvailable"]) done(@NO, nil);
    else done(nil, @"Biometrics unavailable on tvOS");
#endif
})
