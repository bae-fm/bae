// Makes two virtual displays of 1600 by 1200 points at two pixels a point, the
// Mac's main display and the one that the Mac app's window tests draw on
// (BUILDS_DISPLAY). Prints the number of the tests' display once both show that
// mode and the first is the main one, and keeps both until the process ends.
// `builds-next` keeps such displays on a development Mac.
//
//   clang -fobjc-arc -framework AppKit display.m -o display && ./display
//
// AppKit gives a window that is on no screen yet, such as a new sheet, the main
// display's pixels a point. A GitHub Mac's own display has one, so with that
// display as the main one, SwiftUI lays a new sheet out at one pixel a point and
// again at two once the sheet shows on the tests' display, in the same turn of
// the run loop or in a later one. The tests count those turns and SwiftUI's
// layout questions. The tests' display is not the main one: the shots move the
// Mac's pointer off their display to the main one, and fail when their display
// is the main one.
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

static CGVirtualDisplay *mainDisplay, *testDisplay;
static BOOL printed = NO;

static void fail(NSString *reason) {
    fprintf(stderr, "%s\n", reason.UTF8String);
    exit(1);
}

static BOOL isWanted(CGDisplayModeRef mode) {
    return CGDisplayModeGetWidth(mode) == WIDTH && CGDisplayModeGetHeight(mode) == HEIGHT &&
        CGDisplayModeGetPixelWidth(mode) == WIDTH * SCALE && CGDisplayModeGetPixelHeight(mode) == HEIGHT * SCALE;
}

static BOOL showsWantedMode(CGVirtualDisplay *display) {
    CGDisplayModeRef mode = CGDisplayCopyDisplayMode(display.displayID);
    if (!mode) return NO;
    BOOL wanted = isWanted(mode);
    CGDisplayModeRelease(mode);
    return wanted;
}

// Gives the display the wanted mode once it lists it.
static void selectMode(CGVirtualDisplay *display) {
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

// Ends the program when `call` returned an error, which the job's log shows.
static void check(CGError error, NSString *call) {
    if (error != kCGErrorSuccess) fail([NSString stringWithFormat:@"%@ failed with CGError %d.", call, error]);
}

// Puts the main display at the origin, which makes it the main one, the tests'
// display to its right and the Mac's other displays in a row after them, in one
// change: CoreGraphics moves a display that would overlap another one away from
// the origin.
static void makeMain(void) {
    CGDirectDisplayID online[16];
    uint32_t count = 0;
    check(CGGetOnlineDisplayList(16, online, &count), @"CGGetOnlineDisplayList");
    CGDisplayConfigRef configuration;
    check(CGBeginDisplayConfiguration(&configuration), @"CGBeginDisplayConfiguration");
    check(CGConfigureDisplayOrigin(configuration, mainDisplay.displayID, 0, 0), @"CGConfigureDisplayOrigin");
    check(CGConfigureDisplayOrigin(configuration, testDisplay.displayID, (int32_t)WIDTH, 0), @"CGConfigureDisplayOrigin");
    int32_t x = (int32_t)WIDTH * 2;
    for (uint32_t i = 0; i < count; i++) {
        if (online[i] == mainDisplay.displayID || online[i] == testDisplay.displayID) continue;
        check(CGConfigureDisplayOrigin(configuration, online[i], x, 0), @"CGConfigureDisplayOrigin");
        x += (int32_t)CGDisplayBounds(online[i]).size.width;
    }
    check(CGCompleteDisplayConfiguration(configuration, kCGConfigureForSession), @"CGCompleteDisplayConfiguration");
}

// CoreGraphics calls this at each change to the Mac's displays.
static void displaysChanged(CGDirectDisplayID changed, CGDisplayChangeSummaryFlags flags, void *context) {
    if (printed || !testDisplay || (flags & kCGDisplayBeginConfigurationFlag)) return;
    for (CGVirtualDisplay *display in @[mainDisplay, testDisplay]) {
        if (!showsWantedMode(display)) {
            dispatch_async(dispatch_get_main_queue(), ^{ selectMode(display); });
            return;
        }
    }
    if (!CGDisplayIsMain(mainDisplay.displayID)) {
        dispatch_async(dispatch_get_main_queue(), ^{ makeMain(); });
        return;
    }
    printed = YES;
    printf("%u\n", testDisplay.displayID);
    fflush(stdout);
}

static CGVirtualDisplay *makeDisplay(NSString *name, unsigned int serial) {
    CGVirtualDisplayDescriptor *descriptor = [NSClassFromString(@"CGVirtualDisplayDescriptor") new];
    descriptor.queue = dispatch_queue_create(name.UTF8String, NULL);
    descriptor.name = name;
    descriptor.maxPixelsWide = WIDTH * SCALE;
    descriptor.maxPixelsHigh = HEIGHT * SCALE;
    descriptor.sizeInMillimeters = CGSizeMake(600, 450);
    descriptor.vendorID = 0xB11D;
    descriptor.productID = 0xB11E;
    descriptor.serialNum = serial;
    CGVirtualDisplay *display = [[NSClassFromString(@"CGVirtualDisplay") alloc] initWithDescriptor:descriptor];
    if (!display) fail(@"CoreGraphics made no virtual display.");

    CGVirtualDisplaySettings *settings = [NSClassFromString(@"CGVirtualDisplaySettings") new];
    settings.hiDPI = 1;
    settings.modes = @[[[NSClassFromString(@"CGVirtualDisplayMode") alloc] initWithWidth:WIDTH
                                                                                  height:HEIGHT
                                                                             refreshRate:60]];
    if (![display applySettings:settings]) fail(@"CoreGraphics refused the virtual display's settings.");
    return display;
}

int main(void) {
    @autoreleasepool {
        // CoreGraphics tells a process of a new display's modes only while it
        // runs an application.
        [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyProhibited];
        CGDisplayRegisterReconfigurationCallback(displaysChanged, NULL);

        mainDisplay = makeDisplay(@"bae main display", 1);
        testDisplay = makeDisplay(@"bae test display", 2);

        dispatch_async(dispatch_get_main_queue(), ^{
            selectMode(mainDisplay);
            selectMode(testDisplay);
        });
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, READY_LIMIT * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            if (!showsWantedMode(mainDisplay) || !showsWantedMode(testDisplay))
                fail(@"A virtual display never showed 1600 by 1200 points at two pixels a point.");
            if (!printed) fail(@"The first virtual display never became the Mac's main display.");
        });
        [NSApp run];
    }
}
