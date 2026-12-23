// Makes a virtual display of 1600 by 1200 points at two pixels a point, prints
// its number once it shows that mode, and keeps it until the process ends. The
// Mac app's window tests and shots draw on it (BUILDS_DISPLAY), as they do on
// the displays that builds keeps on a development Mac.
//
//   clang -fobjc-arc -framework AppKit display.m -o display && ./display
//
// CoreGraphics makes a virtual display through private classes alone, which no
// SDK header declares, so this file declares what it calls of them.

#import <AppKit/AppKit.h>

@interface CGVirtualDisplayMode : NSObject
- (instancetype)initWithWidth:(unsigned int)width height:(unsigned int)height refreshRate:(double)refreshRate;
@end

@interface CGVirtualDisplaySettings : NSObject
@property(retain) NSArray<CGVirtualDisplayMode *> *modes;
@property unsigned int hiDPI;
@end

@interface CGVirtualDisplayDescriptor : NSObject
@property(retain) dispatch_queue_t queue;
@property(retain) NSString *name;
@property unsigned int maxPixelsWide;
@property unsigned int maxPixelsHigh;
@property CGSize sizeInMillimeters;
@property unsigned int vendorID;
@property unsigned int productID;
@property unsigned int serialNum;
@end

@interface CGVirtualDisplay : NSObject
@property(readonly) CGDirectDisplayID displayID;
- (instancetype)initWithDescriptor:(CGVirtualDisplayDescriptor *)descriptor;
- (BOOL)applySettings:(CGVirtualDisplaySettings *)settings;
@end

static const size_t WIDTH = 1600, HEIGHT = 1200, SCALE = 2;
static const NSTimeInterval READY_LIMIT = 60;

static CGVirtualDisplay *display;

static void fail(NSString *reason) {
    fprintf(stderr, "%s\n", reason.UTF8String);
    exit(1);
}

static BOOL isWanted(CGDisplayModeRef mode) {
    return CGDisplayModeGetWidth(mode) == WIDTH && CGDisplayModeGetHeight(mode) == HEIGHT &&
        CGDisplayModeGetPixelWidth(mode) == WIDTH * SCALE && CGDisplayModeGetPixelHeight(mode) == HEIGHT * SCALE;
}

static BOOL showsWantedMode(void) {
    CGDisplayModeRef mode = CGDisplayCopyDisplayMode(display.displayID);
    if (!mode) return NO;
    BOOL wanted = isWanted(mode);
    CGDisplayModeRelease(mode);
    return wanted;
}

// Gives the display the wanted mode once it lists it.
static void selectMode(void) {
    NSDictionary *options = @{(__bridge id)kCGDisplayShowDuplicateLowResolutionModes: @YES};
    NSArray *modes = CFBridgingRelease(CGDisplayCopyAllDisplayModes(display.displayID, (__bridge CFDictionaryRef)options));
    for (id each in modes) {
        CGDisplayModeRef mode = (__bridge CGDisplayModeRef)each;
        if (!isWanted(mode)) continue;
        CGDisplayConfigRef configuration;
        if (CGBeginDisplayConfiguration(&configuration) != kCGErrorSuccess) return;
        CGConfigureDisplayWithDisplayMode(configuration, display.displayID, mode, NULL);
        CGCompleteDisplayConfiguration(configuration, kCGConfigureForSession);
        return;
    }
}

// CoreGraphics calls this at each change to the Mac's displays.
static void displaysChanged(CGDirectDisplayID changed, CGDisplayChangeSummaryFlags flags, void *context) {
    static BOOL printed = NO;
    if (printed || !display || (flags & kCGDisplayBeginConfigurationFlag)) return;
    if (!showsWantedMode()) {
        dispatch_async(dispatch_get_main_queue(), ^{ selectMode(); });
        return;
    }
    printed = YES;
    printf("%u\n", display.displayID);
    fflush(stdout);
}

int main(void) {
    @autoreleasepool {
        // CoreGraphics tells a process of a new display's modes only while it
        // runs an application.
        [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyProhibited];
        CGDisplayRegisterReconfigurationCallback(displaysChanged, NULL);

        CGVirtualDisplayDescriptor *descriptor = [NSClassFromString(@"CGVirtualDisplayDescriptor") new];
        descriptor.queue = dispatch_queue_create("bae test display", NULL);
        descriptor.name = @"bae test display";
        descriptor.maxPixelsWide = WIDTH * SCALE;
        descriptor.maxPixelsHigh = HEIGHT * SCALE;
        descriptor.sizeInMillimeters = CGSizeMake(600, 450);
        descriptor.vendorID = 0xB11D;
        descriptor.productID = 0xB11E;
        descriptor.serialNum = 1;
        display = [[NSClassFromString(@"CGVirtualDisplay") alloc] initWithDescriptor:descriptor];
        if (!display) fail(@"CoreGraphics made no virtual display.");

        CGVirtualDisplaySettings *settings = [NSClassFromString(@"CGVirtualDisplaySettings") new];
        settings.hiDPI = 1;
        settings.modes = @[[[NSClassFromString(@"CGVirtualDisplayMode") alloc] initWithWidth:WIDTH
                                                                                      height:HEIGHT
                                                                                 refreshRate:60]];
        if (![display applySettings:settings]) fail(@"CoreGraphics refused the virtual display's settings.");

        dispatch_async(dispatch_get_main_queue(), ^{ selectMode(); });
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, READY_LIMIT * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            if (!showsWantedMode()) fail(@"The virtual display never showed 1600 by 1200 points at two pixels a point.");
        });
        [NSApp run];
    }
}
