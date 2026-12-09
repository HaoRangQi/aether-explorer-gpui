#import <Cocoa/Cocoa.h>

// Minimal Finder service provider. It writes the selected file URLs into
// Aether's inbox and activates the application; the app consumes the request
// on its own main-thread poll. Keeping the hand-off in the shared data
// directory avoids URL length limits and LaunchServices scheme races.
@interface AetherFinderService : NSObject
- (void)showInAether:(NSPasteboard *)pboard
            userData:(NSString *)userData
               error:(NSString **)error;
@end

@implementation AetherFinderService
- (void)showInAether:(NSPasteboard *)pboard
            userData:(NSString *)userData
               error:(NSString **)error {
  (void)userData;
  NSMutableArray<NSString *> *paths = [NSMutableArray array];
  NSArray<NSURL *> *urls = [pboard readObjectsForClasses:@[ NSURL.class ] options:@{}];
  for (NSURL *url in urls) {
    if (url.isFileURL && url.path.length > 0) {
      [paths addObject:url.path];
    }
  }
  if (paths.count == 0) {
    NSArray<NSString *> *filenames = [pboard propertyListForType:NSFilenamesPboardType];
    if ([filenames isKindOfClass:NSArray.class]) {
      for (id value in filenames) {
        if ([value isKindOfClass:NSString.class] && [value length] > 0) {
          [paths addObject:value];
        }
      }
    }
  }
  if (paths.count == 0) {
    if (error) {
      *error = @"Aether could not read the selected files.";
    }
    [NSApp terminate:nil];
    return;
  }

  NSString *inbox = NSProcessInfo.processInfo.environment[@"AETHER_FINDER_INBOX"];
  if (inbox.length == 0) {
    inbox = @"/tmp/aether-finder-inbox";
  }
  NSError *directoryError = nil;
  BOOL ready = [[NSFileManager defaultManager] createDirectoryAtPath:inbox
                                        withIntermediateDirectories:YES
                                                         attributes:nil
                                                              error:&directoryError];
  if (!ready) {
    if (error) {
      *error = directoryError.localizedDescription ?: @"Aether inbox is unavailable.";
    }
    [NSApp terminate:nil];
    return;
  }

  NSString *request = [inbox stringByAppendingPathComponent:
                                 [NSString stringWithFormat:@"finder-%@.json",
                                                            NSUUID.UUID.UUIDString]];
  NSDictionary *payload = @{@"paths" : paths};
  NSData *data = [NSJSONSerialization dataWithJSONObject:payload options:0 error:&directoryError];
  BOOL written = data != nil && [data writeToFile:request
                                          options:NSDataWritingAtomic
                                            error:&directoryError];
  if (!written) {
    if (error) {
      *error = directoryError.localizedDescription ?: @"Aether could not record the selection.";
    }
    [NSApp terminate:nil];
    return;
  }

  NSString *appPath = NSProcessInfo.processInfo.environment[@"AETHER_FINDER_APP"];
  NSURL *appURL = appPath.length > 0 ? [NSURL fileURLWithPath:appPath]
                                     : [[NSWorkspace sharedWorkspace]
                                           URLForApplicationWithBundleIdentifier:
                                               @"com.aether.explorer.gpui"];
  if (appURL == nil) {
    if (error) {
      *error = @"Aether is not installed.";
    }
    [NSApp terminate:nil];
    return;
  }
  BOOL activated = NO;
  for (NSRunningApplication *running in
       [[NSWorkspace sharedWorkspace] runningApplications]) {
    if ([running.bundleURL.path isEqualToString:appURL.path]) {
      activated = [running activateWithOptions:NSApplicationActivateIgnoringOtherApps];
      break;
    }
  }
  if (!activated) {
    NSWorkspaceOpenConfiguration *configuration = [NSWorkspaceOpenConfiguration configuration];
    configuration.activates = YES;
    [[NSWorkspace sharedWorkspace] openApplicationAtURL:appURL
                                          configuration:configuration
                                      completionHandler:nil];
  }
  [NSApp terminate:nil];
}
@end

int main(void) {
  @autoreleasepool {
    [NSApplication sharedApplication];
    AetherFinderService *provider = [AetherFinderService new];
    NSApp.servicesProvider = provider;
    [NSApp run];
  }
  return 0;
}
