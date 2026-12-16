// SPDX-License-Identifier: MIT
#import <UIKit/UIKit.h>
#import <AuthenticationServices/AuthenticationServices.h>

extern void rustopia_prepare_provider(uint64_t attempt, int32_t apple);

// Main queue only. Never print an NSURL, NSError, dashboard or account value.
@interface RustopiaBrowser : NSObject <ASWebAuthenticationPresentationContextProviding>
@property(nonatomic, weak) UIWindow *window;
@property(nonatomic, strong) UIAlertController *progress;
@property(nonatomic, strong) ASWebAuthenticationSession *session;
@property(nonatomic, copy) NSString *provider;
@property(nonatomic) BOOL started;
@end

static RustopiaBrowser *active;
static uint64_t generation;

static UIAlertController *panel(NSString *title, NSString *text) {
    return [UIAlertController alertControllerWithTitle:title message:text
        preferredStyle:UIAlertControllerStyleAlert];
}

@implementation RustopiaBrowser
- (ASPresentationAnchor)presentationAnchorForWebAuthenticationSession:(ASWebAuthenticationSession *)session {
    return self.window;
}

- (void)finish:(NSString *)event {
    if (active != self) return;
    self.session = nil;
    NSString *summary = [NSString stringWithFormat:@"%@\n%@\n%@\n\nNo game session created.",
        self.provider, self.started ? @"Dashboard ready • Browser started" : @"Browser did not start", event];
    NSLog(@"Rustopia browser test %@", summary);
    UIAlertController *result = panel(@"Browser diagnostics", summary);
    [result addAction:[UIAlertAction actionWithTitle:@"Done" style:UIAlertActionStyleDefault handler:nil]];
    [self.window.rootViewController presentViewController:result animated:YES completion:nil];
    active = nil;
}

- (void)open:(NSURL *)url {
    __weak RustopiaBrowser *weakSelf = self;
    // A session-scoped callback only. No global registration or claim on
    // the original application's scheme. A URL is never proof of identity.
    self.session = [[ASWebAuthenticationSession alloc] initWithURL:url
        callbackURLScheme:@"personal.growtopia.rewrite"
        completionHandler:^(NSURL *callback, NSError *error) {
            BOOL returned = callback != nil && error == nil;
            BOOL cancelled = [error.domain isEqualToString:ASWebAuthenticationSessionErrorDomain]
                && error.code == ASWebAuthenticationSessionErrorCodeCanceledLogin;
            dispatch_async(dispatch_get_main_queue(), ^{
                [weakSelf finish:returned ? @"App callback received (unverified)"
                    : cancelled ? @"Cancelled or closed without a callback" : @"Browser session failed"];
            });
        }];
    self.session.presentationContextProvider = self;
    self.session.prefersEphemeralWebBrowserSession = YES;
    self.started = [self.session start];
    if (!self.started) [self finish:@"iOS declined the browser session"];
    else NSLog(@"Rustopia browser test started");
}

- (void)prepare:(BOOL)apple {
    self.provider = apple ? @"Apple" : @"Google";
    self.progress = panel(@"Browser diagnostics", @"Looking up the server and requesting the login page…");
    [self.progress addAction:[UIAlertAction actionWithTitle:@"Cancel" style:UIAlertActionStyleCancel
        handler:^(UIAlertAction *action) { active = nil; }]];
    [self.window.rootViewController presentViewController:self.progress animated:YES completion:^{
        if (active == self) rustopia_prepare_provider(generation, apple);
    }];
}
@end

void rustopia_link_ready(uint64_t attempt, const char *link, int32_t error) {
    @autoreleasepool {
        NSURL *url = link ? [NSURL URLWithString:[NSString stringWithUTF8String:link]] : nil;
        dispatch_async(dispatch_get_main_queue(), ^{
            RustopiaBrowser *test = active;
            if (!test || attempt != generation) return;
            [test.progress dismissViewControllerAnimated:YES completion:^{
                if (active != test) return;
                test.progress = nil;
                if (url) [test open:url];
                else [test finish:error == 1 ? @"Server lookup unavailable"
                    : error == 2 ? @"Dashboard request failed" : @"No supported provider link on dashboard"];
            }];
        });
    }
}

void rustopia_browser_test(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (active) return;
        UIWindow *window = nil;
        for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
            if (scene.activationState != UISceneActivationStateForegroundActive ||
                ![scene isKindOfClass:UIWindowScene.class]) continue;
            window = ((UIWindowScene *)scene).keyWindow;
            if (window) break;
        }
        if (!window) {
            for (UIWindow *candidate in UIApplication.sharedApplication.windows)
                if (candidate.isKeyWindow) { window = candidate; break; }
        }
        if (!window.rootViewController || window.rootViewController.presentedViewController) return;
        UIAlertController *menu = panel(@"Browser diagnostics",
            @"Test the official provider page. Close it before entering credentials. This build cannot complete game sign-in.");
        for (NSString *provider in @[@"Google", @"Apple"]) {
            [menu addAction:[UIAlertAction actionWithTitle:provider style:UIAlertActionStyleDefault
                handler:^(UIAlertAction *action) {
                    generation++;
                    active = [RustopiaBrowser new];
                    active.window = window;
                    [active prepare:[provider isEqualToString:@"Apple"]];
                }]];
        }
        [menu addAction:[UIAlertAction actionWithTitle:@"Cancel" style:UIAlertActionStyleCancel handler:nil]];
        [window.rootViewController presentViewController:menu animated:YES completion:nil];
    });
}
