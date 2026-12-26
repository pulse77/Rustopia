// SPDX-License-Identifier: MIT
#import <UIKit/UIKit.h>
#import <AuthenticationServices/AuthenticationServices.h>

// Status 0 returns the address, 1 means cancelled, 2 means failed.
extern void rustopia_browser_result(uint64_t attempt, int32_t status, const char *url);

// Main queue only. Never print an NSURL, NSError or account value.
@interface RustopiaBrowser : NSObject <ASWebAuthenticationPresentationContextProviding>
@property(nonatomic) uint64_t attempt;
@property(nonatomic, weak) UIWindow *window;
@property(nonatomic, strong) UIAlertController *menu;
@property(nonatomic, strong) ASWebAuthenticationSession *session;
@end

static RustopiaBrowser *active;

@implementation RustopiaBrowser
- (ASPresentationAnchor)presentationAnchorForWebAuthenticationSession:(ASWebAuthenticationSession *)session {
    return self.window;
}

- (void)finish:(int32_t)status url:(NSURL *)url {
    if (active != self) return;
    active = nil;
    self.session = nil;
    self.menu = nil;
    rustopia_browser_result(self.attempt, status, url.absoluteString.UTF8String);
}

- (void)open:(NSURL *)url {
    if (active != self) return;
    self.menu = nil;
    __weak RustopiaBrowser *weakSelf = self;
    // Catches the website's existing return address inside this session only.
    // The scheme is not registered in Info.plist, so links opened elsewhere
    // still reach the original application.
    self.session = [[ASWebAuthenticationSession alloc] initWithURL:url
        callbackURLScheme:@"grow"
        completionHandler:^(NSURL *callback, NSError *error) {
            BOOL returned = callback != nil && error == nil;
            BOOL cancelled = [error.domain isEqualToString:ASWebAuthenticationSessionErrorDomain]
                && error.code == ASWebAuthenticationSessionErrorCodeCanceledLogin;
            dispatch_async(dispatch_get_main_queue(), ^{
                [weakSelf finish:returned ? 0 : cancelled ? 1 : 2 url:returned ? callback : nil];
            });
        }];
    self.session.presentationContextProvider = self;
    // Shared cookies let the provider remember the account.
    self.session.prefersEphemeralWebBrowserSession = NO;
    if (![self.session start]) [self finish:2 url:nil];
}

- (void)choose:(NSURL *)google apple:(NSURL *)apple {
    self.menu = [UIAlertController alertControllerWithTitle:@"Sign in to Growtopia"
        message:@"Your account is checked on the official sign-in page."
        preferredStyle:UIAlertControllerStyleAlert];
    if (google) [self.menu addAction:[UIAlertAction actionWithTitle:@"Google"
        style:UIAlertActionStyleDefault handler:^(UIAlertAction *action) { [self open:google]; }]];
    if (apple) [self.menu addAction:[UIAlertAction actionWithTitle:@"Apple"
        style:UIAlertActionStyleDefault handler:^(UIAlertAction *action) { [self open:apple]; }]];
    [self.menu addAction:[UIAlertAction actionWithTitle:@"Cancel"
        style:UIAlertActionStyleCancel handler:^(UIAlertAction *action) { [self finish:1 url:nil]; }]];
    [self.window.rootViewController presentViewController:self.menu animated:YES completion:nil];
}
@end

static UIWindow *currentWindow(void) {
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if (scene.activationState != UISceneActivationStateForegroundActive ||
            ![scene isKindOfClass:UIWindowScene.class]) continue;
        UIWindow *window = ((UIWindowScene *)scene).keyWindow;
        if (window) return window;
    }
    for (UIWindow *window in UIApplication.sharedApplication.windows)
        if (window.isKeyWindow) return window;
    return nil;
}

static void dismiss(RustopiaBrowser *browser) {
    [browser.session cancel];
    [browser.menu dismissViewControllerAnimated:YES completion:nil];
    browser.session = nil;
    browser.menu = nil;
}

void rustopia_browser_open(uint64_t attempt, const char *google, const char *apple) {
    @autoreleasepool {
        NSURL *googleURL = google ? [NSURL URLWithString:[NSString stringWithUTF8String:google]] : nil;
        NSURL *appleURL = apple ? [NSURL URLWithString:[NSString stringWithUTF8String:apple]] : nil;
        dispatch_async(dispatch_get_main_queue(), ^{
            UIWindow *window = currentWindow();
            if (active || (!googleURL && !appleURL) || !window.rootViewController
                || window.rootViewController.presentedViewController) {
                rustopia_browser_result(attempt, 2, NULL);
                return;
            }
            active = [RustopiaBrowser new];
            active.attempt = attempt;
            active.window = window;
            [active choose:googleURL apple:appleURL];
        });
    }
}

void rustopia_browser_cancel(uint64_t attempt) {
    dispatch_async(dispatch_get_main_queue(), ^{
        RustopiaBrowser *browser = active;
        if (!browser || browser.attempt != attempt) return;
        active = nil;
        dismiss(browser);
    });
}
