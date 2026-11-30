#import <AppKit/AppKit.h>

// A document-open event alone deliberately leaves the window miniaturized.
// Like a terminal, this app restores its existing window on an app reopen event.
@interface TerminalFixture : NSObject <NSApplicationDelegate, NSWindowDelegate>
@property NSWindow *window;
@property NSString *journal;
@property BOOL ready;
@end

@implementation TerminalFixture
- (void)record:(NSString *)event path:(NSString *)path {
    NSDictionary *entry = @{
        @"event": event, @"path": path ?: @"", @"pid": @(getpid()),
        @"minimized": @(self.window.miniaturized),
        @"visible": @(self.window.visible), @"active": @(NSApp.active)
    };
    NSMutableData *line = [[NSJSONSerialization dataWithJSONObject:entry options:0 error:nil] mutableCopy];
    [line appendData:[@"\n" dataUsingEncoding:NSUTF8StringEncoding]];
    NSFileHandle *file = [NSFileHandle fileHandleForWritingAtPath:self.journal];
    [file seekToEndOfFile];
    [file writeData:line];
    [file closeFile];
}
- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    self.window = [[NSWindow alloc] initWithContentRect:NSMakeRect(100, 100, 320, 200)
        styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskMiniaturizable
        backing:NSBackingStoreBuffered defer:NO];
    self.window.delegate = self;
    [self.window orderFront:nil];
    [self.window miniaturize:nil];
}
- (void)windowDidMiniaturize:(NSNotification *)notification {
    [self record:self.ready ? @"minimized-again" : @"ready" path:nil];
    self.ready = YES;
}
- (void)application:(NSApplication *)sender openFiles:(NSArray<NSString *> *)paths {
    for (NSString *path in paths) [self record:@"directory" path:path];
    [sender replyToOpenOrPrint:NSApplicationDelegateReplySuccess];
}
- (BOOL)applicationShouldHandleReopen:(NSApplication *)sender hasVisibleWindows:(BOOL)visible {
    if (!self.ready) return YES;
    [self.window deminiaturize:nil];
    [self.window makeKeyAndOrderFront:nil];
    return YES;
}
- (void)windowDidDeminiaturize:(NSNotification *)notification {
    [self record:@"reopen" path:nil];
    // Reset only this fixture window for the second invocation.
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC), dispatch_get_main_queue(), ^{
        [self.window miniaturize:nil];
    });
}
@end

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        NSApplication *app = NSApplication.sharedApplication;
        TerminalFixture *delegate = [TerminalFixture new];
        delegate.journal = @(argv[1]);
        app.delegate = delegate;
        [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        [app run];
    }
}
