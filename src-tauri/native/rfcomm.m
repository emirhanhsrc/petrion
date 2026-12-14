// Minimal C surface over IOBluetooth. Channel work happens on the main queue,
// where IOBluetooth delivers its delegate callbacks.
#import <Foundation/Foundation.h>
#import <IOBluetooth/IOBluetooth.h>
#import <CoreGraphics/CoreGraphics.h>
#include <dlfcn.h>

enum { FB_EVENT_OPEN = 0, FB_EVENT_DATA = 1, FB_EVENT_CLOSED = 2 };

typedef void (*fb_event_cb)(uint64_t session, int kind, int status, const uint8_t *data, size_t len);
typedef void (*fb_device_cb)(void *ctx, const char *name, const char *address, int connected);

@interface FBLink : NSObject <IOBluetoothRFCOMMChannelDelegate>
@property(nonatomic, assign) uint64_t session;
@property(nonatomic, assign) fb_event_cb callback;
@property(nonatomic, strong) IOBluetoothRFCOMMChannel *channel;
@end

static NSMutableDictionary<NSNumber *, FBLink *> *FBLinks(void) {
    static NSMutableDictionary *links;
    static dispatch_once_t once;
    dispatch_once(&once, ^{ links = [NSMutableDictionary new]; });
    return links; // main queue only
}

@implementation FBLink
- (void)emit:(int)kind status:(int)status data:(const void *)data length:(size_t)length {
    if (self.callback) self.callback(self.session, kind, status, data, length);
}
- (void)rfcommChannelOpenComplete:(IOBluetoothRFCOMMChannel *)channel status:(IOReturn)error {
    [self emit:FB_EVENT_OPEN status:error data:NULL length:0];
}
- (void)rfcommChannelData:(IOBluetoothRFCOMMChannel *)channel data:(void *)data length:(size_t)length {
    [self emit:FB_EVENT_DATA status:0 data:data length:length];
}
- (void)rfcommChannelClosed:(IOBluetoothRFCOMMChannel *)channel {
    [self emit:FB_EVENT_CLOSED status:0 data:NULL length:0];
}
- (void)rfcommChannelWriteComplete:(IOBluetoothRFCOMMChannel *)channel refcon:(void *)refcon status:(IOReturn)error {
    free(refcon);
}
@end

static IOBluetoothDevice *FBDevice(const char *address) {
    return [IOBluetoothDevice deviceWithAddressString:[NSString stringWithUTF8String:address]];
}

// macOS has no public brightness API; DisplayServices is what System Settings uses.
// Returns the new level in percent, or -1 if this display cannot be controlled.
int fb_step_brightness(float delta) {
    void *lib = dlopen("/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices", RTLD_LAZY);
    if (!lib) return -1;
    int (*get)(CGDirectDisplayID, float *) = (int (*)(CGDirectDisplayID, float *))dlsym(lib, "DisplayServicesGetBrightness");
    int (*set)(CGDirectDisplayID, float) = (int (*)(CGDirectDisplayID, float))dlsym(lib, "DisplayServicesSetBrightness");
    float level = 0;
    if (!get || !set || get(CGMainDisplayID(), &level) != 0) return -1;
    level = MAX(0.0f, MIN(1.0f, level + delta));
    if (set(CGMainDisplayID(), level) != 0) return -1;
    return (int)(level * 100.0f + 0.5f);
}

int fb_power_on(void) {
    @autoreleasepool {
        IOBluetoothHostController *host = [IOBluetoothHostController defaultController];
        return host != nil && host.powerState == kBluetoothHCIPowerStateON;
    }
}

void fb_host_address(char *out, size_t size) {
    @autoreleasepool {
        NSString *address = [IOBluetoothHostController defaultController].addressAsString ?: @"";
        strlcpy(out, address.UTF8String, size);
    }
}

void fb_paired_devices(void *ctx, fb_device_cb cb) {
    @autoreleasepool {
        for (IOBluetoothDevice *device in [IOBluetoothDevice pairedDevices]) {
            cb(ctx, (device.name ?: @"").UTF8String, (device.addressString ?: @"").UTF8String, device.isConnected);
        }
    }
}

int fb_is_connected(const char *address) {
    @autoreleasepool { return FBDevice(address).isConnected; }
}

int fb_connect(const char *address) {
    @autoreleasepool { return [FBDevice(address) openConnection]; }
}

int fb_disconnect(const char *address) {
    @autoreleasepool { return [FBDevice(address) closeConnection]; }
}

void fb_open(const char *address, uint8_t fallback_channel, uint64_t session, fb_event_cb callback) {
    NSString *addr = [NSString stringWithUTF8String:address];
    dispatch_async(dispatch_get_main_queue(), ^{
        FBLink *link = [FBLink new];
        link.session = session;
        link.callback = callback;
        IOBluetoothDevice *device = [IOBluetoothDevice deviceWithAddressString:addr];
        // A model with a known channel passes it; 0 means ask the service record.
        BluetoothRFCOMMChannelID channelID = fallback_channel ? fallback_channel : 1;
        IOBluetoothSDPServiceRecord *record =
            [device getServiceRecordForUUID:[IOBluetoothSDPUUID uuid16:kBluetoothSDPUUID16ServiceClassSerialPort]];
        BluetoothRFCOMMChannelID found = 0;
        if (!fallback_channel && record && [record getRFCOMMChannelID:&found] == kIOReturnSuccess) channelID = found;

        IOBluetoothRFCOMMChannel *channel = nil;
        IOReturn result = [device openRFCOMMChannelAsync:&channel withChannelID:channelID delegate:link];
        if (result != kIOReturnSuccess || channel == nil) {
            [link emit:FB_EVENT_OPEN status:(result ?: kIOReturnError) data:NULL length:0];
            return;
        }
        link.channel = channel;
        FBLinks()[@(session)] = link;
    });
}

void fb_write(uint64_t session, const uint8_t *data, size_t length) {
    void *copy = malloc(length);
    memcpy(copy, data, length);
    dispatch_async(dispatch_get_main_queue(), ^{
        FBLink *link = FBLinks()[@(session)];
        if (!link || [link.channel writeAsync:copy length:(UInt16)length refcon:copy] != kIOReturnSuccess) free(copy);
    });
}

void fb_close(uint64_t session) {
    dispatch_async(dispatch_get_main_queue(), ^{
        FBLink *link = FBLinks()[@(session)];
        if (!link) return;
        link.callback = NULL;
        [link.channel closeChannel];
        [FBLinks() removeObjectForKey:@(session)];
    });
}
