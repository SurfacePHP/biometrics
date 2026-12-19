#import <LocalAuthentication/LocalAuthentication.h>
#define PLUGIN_ID "biometrics"
#include "abi.h"
#include "requests.h"

static void start(NSString *operation, NSDictionary *payload, NSString *token) {
    LAContext *context = [[LAContext alloc] init];
    if ([operation isEqualToString:@"isAvailable"]) {
        finish_request(token, success(@([context canEvaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics error:NULL])));
        return;
    }
    if (![operation isEqualToString:@"authenticate"]) { finish_request(token, failure(@"Unknown biometrics operation.")); return; }
    NSString *reason = text(payload, @"title");
    if (!reason.length) { finish_request(token, failure(@"Authentication requires a reason.")); return; }
    static LAContext *activeContext;
    if (activeContext) { finish_request(token, failure(@"Biometric authentication is already in progress.")); return; }
    NSError *error = nil;
    if (![context canEvaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics error:&error]) {
        finish_request(token, failure(@"Biometric authentication unavailable."));
        return;
    }
    activeContext = context;
    @try {
        [context evaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics localizedReason:reason
        reply:^(BOOL authenticated, NSError *error) {
            NSDictionary *result;
            if (authenticated) result = success(@YES);
            else if (error.code == LAErrorUserCancel || error.code == LAErrorSystemCancel ||
                error.code == LAErrorAppCancel || error.code == LAErrorUserFallback)
                result = success(@NO);
            else result = failure(@"Biometric authentication failed.");
            dispatch_async(dispatch_get_main_queue(), ^{
                activeContext = nil;
                finish_request(token, result);
            });
        }];
    } @catch (NSException *exception) {
        activeContext = nil;
        finish_request(token, failure(@"Cannot start biometric authentication."));
    }
}

static NSDictionary *dispatch(NSString *operation, NSDictionary *payload) {
    return submit(operation, payload, ^(NSString *token) { start(operation,payload,token); });
}
