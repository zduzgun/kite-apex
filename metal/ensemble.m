// Metal bridge for the three hash-pinned, batch-one GNINA graphs only.
// ARC owns the graph and queue. No Python, runtime download or file conversion.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#import <MetalPerformanceShadersGraph/MetalPerformanceShadersGraph.h>
#include <stdio.h>

typedef MPSGraphTensor T;
@interface KiteMetal : NSObject
@property(nonatomic,strong) MPSGraph *graph;
@property(nonatomic,strong) T *input;
@property(nonatomic,strong) T *output;
@property(nonatomic,strong) id<MTLCommandQueue> queue;
@property(nonatomic,strong) id<MTLBuffer> grid;
@property(nonatomic,strong) MPSGraphTensorData *feed;
@end
@implementation KiteMetal
@end

static void check(BOOL ok, NSString *reason) {
    if (!ok) [NSException raise:@"KiteMetal" format:@"%@", reason];
}
static void describe(char *buf, size_t n, NSString *s) {
    if (n) snprintf(buf, n, "%s", s.UTF8String ?: "Unknown Metal error");
}
// Keep features in [D,H,W,C] so depth is the batch dimension of a Metal
// 2-D convolution. Stacking adjacent depth slices on the channel axis
// computes the original 3-D cross-correlation with one FP32 convolution.
static T *conv3d(MPSGraph *g, T *x, T *w, NSUInteger p) {
    NSInteger depth = [x.shape[0] integerValue];
    NSInteger channels = [x.shape[3] integerValue];
    NSInteger width = [w.shape[2] integerValue];
    check((p==1 && width==3) || (p==0 && width==1), @"Unsupported convolution");
    if (p) {
        NSArray *border = @[@1,@0,@0,@0];
        T *padded = [g padTensor:x withPaddingMode:MPSGraphPaddingModeConstant
                       leftPadding:border rightPadding:border constantValue:0 name:nil];
        T *before = [g sliceTensor:padded dimension:0 start:0 length:depth name:nil];
        T *after = [g sliceTensor:padded dimension:0 start:2 length:depth name:nil];
        x = [g concatTensors:@[before,x,after] dimension:3 name:nil];
    }
    // OIDHW -> HWDIO -> HW(DI)O, preserving the z-major channel packing above.
    T *permuted = [g transposeTensor:w permutation:@[@3,@4,@2,@1,@0] name:nil];
    T *filter = [g reshapeTensor:permuted withShape:@[@(width),@(width),@(width*channels),w.shape[0]] name:nil];
    MPSGraphConvolution2DOpDescriptor *desc = [MPSGraphConvolution2DOpDescriptor
        descriptorWithStrideInX:1 strideInY:1 dilationRateInX:1 dilationRateInY:1 groups:1
        paddingLeft:p paddingRight:p paddingTop:p paddingBottom:p
        paddingStyle:MPSGraphPaddingStyleExplicit dataLayout:MPSGraphTensorNamedDataLayoutNHWC
        weightsLayout:MPSGraphTensorNamedDataLayoutHWIO];
    return [g convolution2DWithSourceTensor:x weightsTensor:filter descriptor:desc name:nil];
}

static T *pool(MPSGraph *g, T *v, NSNumber *width, BOOL avg) {
    NSArray *window = @[width,width,width,@1];
    MPSGraphPooling4DOpDescriptor *desc =
        [MPSGraphPooling4DOpDescriptor descriptorWithKernelSizes:window strides:window
          dilationRates:@[@1,@1,@1,@1] paddingValues:@[@0,@0,@0,@0,@0,@0,@0,@0]
          paddingStyle:MPSGraphPaddingStyleExplicit];
    return avg ? [g avgPooling4DWithSourceTensor:v descriptor:desc name:nil]
                 : [g maxPooling4DWithSourceTensor:v descriptor:desc name:nil];
}
static T *build(KiteMetal *ctx, NSDictionary *model, const unsigned char *data, size_t len) {
    MPSGraph *g = ctx.graph;
    NSMutableDictionary<NSString *, T *> *v = [@{@"grid":
        [g transposeTensor:[g reshapeTensor:ctx.input withShape:@[@28,@48,@48,@48] name:nil]
               permutation:@[@1,@2,@3,@0] name:nil]} mutableCopy];
    for (NSDictionary *w in model[@"weights"]) {
        size_t start = [w[@"start"] unsignedLongLongValue], n = [w[@"size"] unsignedLongLongValue];
        check(start <= len && n <= len - start, @"Invalid constant range");
        v[w[@"name"]] = [g constantWithData:[NSData dataWithBytes:data+start length:n]
                                     shape:w[@"shape"] dataType:MPSDataTypeFloat32];
    }
    for (NSDictionary *node in model[@"nodes"]) {
        NSString *op = node[@"op"];
        NSArray *in = node[@"inputs"];
        T *x = v[in[0]], *y = nil;
        check(x != nil, @"Missing CNN input");
        if ([op isEqual:@"Conv"]) {
            NSUInteger p = [node[@"pad"] unsignedIntegerValue];
            y = conv3d(g,x,v[in[1]],p);
            y = [g additionWithPrimaryTensor:y secondaryTensor:v[in[2]] name:nil];
        } else if ([op isEqual:@"Relu"]) {
            y = [g reLUWithTensor:x name:nil];
        } else if ([op isEqual:@"BatchNormalization"]) {
            y = [g normalizationWithTensor:x meanTensor:v[in[3]] varianceTensor:v[in[4]]
                     gammaTensor:v[in[1]] betaTensor:v[in[2]]
                     epsilon:[node[@"epsilon"] floatValue] name:nil];
        } else if ([op isEqual:@"Concat"]) {
            NSMutableArray *layers = [NSMutableArray new];
            for (NSString *key in in) [layers addObject:v[key]];
            y = [g concatTensors:layers dimension:3 name:nil];
        } else if ([op isEqual:@"MaxPool"] || [op isEqual:@"AveragePool"]) {
            y = pool(g,x,node[@"width"],[op isEqual:@"AveragePool"]);
        } else if ([op isEqual:@"Reshape"] || [op isEqual:@"Squeeze"]) {
            // Flatten and keep [1,1] for the affinity head to concatenate below.
            if (x.shape.count == 4) x = [g transposeTensor:x permutation:@[@3,@0,@1,@2] name:nil];
            y = [g reshapeTensor:x withShape:@[@1,@(-1)] name:nil];
        } else if ([op isEqual:@"Gemm"]) {
            T *w = [g transposeTensor:v[in[1]] dimension:0 withDimension:1 name:nil];
            y = [g matrixMultiplicationWithPrimaryTensor:x secondaryTensor:w name:nil];
            y = [g additionWithPrimaryTensor:y secondaryTensor:v[in[2]] name:nil];
        }
        check(y != nil, [@"Unsupported CNN layer " stringByAppendingString:op]);
        v[node[@"out"]] = y;
    }
    check([v[@"pose_logits"].shape isEqual:@[@1,@2]] && [v[@"affinity"].shape isEqual:@[@1,@1]],
          @"Unexpected GNINA output dimensions");
    return [g concatTensors:@[v[@"pose_logits"],v[@"affinity"]] dimension:1 name:nil];
}
void *kite_metal_new(const uint8_t *json, size_t size, const uint8_t *data, size_t len,
                     char *message, size_t cap) {
    @autoreleasepool { @try {
        if (@available(macOS 13.2, *)) {
            id<MTLDevice> device = MTLCreateSystemDefaultDevice();
            check(device != nil, @"No Metal device found");
            KiteMetal *ctx = [KiteMetal new];
            ctx.queue = [device newCommandQueue];
            ctx.grid = [device newBufferWithLength:28*48*48*48*sizeof(float) options:MTLResourceStorageModeShared];
            check(ctx.queue && ctx.grid, @"Metal buffer or queue allocation failed");
            ctx.graph = [MPSGraph new];
            NSArray *shape = @[@1,@28,@48,@48,@48];
            ctx.input = [ctx.graph placeholderWithShape:shape dataType:MPSDataTypeFloat32 name:@"grid"];
            ctx.feed = [[MPSGraphTensorData alloc] initWithMTLBuffer:ctx.grid shape:shape dataType:MPSDataTypeFloat32];
            NSArray *models = [NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:json length:size]
                                                               options:0 error:NULL];
            check(models.count == 3, @"Missing GNINA models");
            NSMutableArray *outputs = [NSMutableArray new];
            for (NSDictionary *model in models) [outputs addObject:build(ctx,model,data,len)];
            ctx.output = [ctx.graph concatTensors:outputs dimension:0 name:nil];
            check([ctx.output.shape isEqual:@[@3,@3]], @"Invalid ensemble output");
            describe(message, cap, device.name);
            return (__bridge_retained void *)ctx;
        }
        describe(message, cap, @"3D CNNs require macOS 13.2 or higher");
    } @catch (NSException *e) { describe(message,cap,e.reason); } }
    return NULL;
}
int kite_metal_run(void *ptr, const float *input, size_t length, float *result, char *error, size_t cap) {
    @autoreleasepool { @try {
        KiteMetal *ctx = (__bridge KiteMetal *)ptr;
        check(length == ctx.grid.length / sizeof(float), @"Incorrect grid length");
        memcpy(ctx.grid.contents,input,ctx.grid.length);
        NSDictionary *out = [ctx.graph runWithMTLCommandQueue:ctx.queue feeds:@{ctx.input:ctx.feed}
                                        targetTensors:@[ctx.output] targetOperations:nil];
        MPSGraphTensorData *td = out[ctx.output];
        check(td && [td.shape isEqual:@[@3,@3]] && td.dataType==MPSDataTypeFloat32, @"Metal output invalid");
        [[td mpsndarray] readBytes:result strideBytes:NULL];
        return 1;
    } @catch (NSException *e) { describe(error,cap,e.reason); } }
    return 0;
}
void kite_metal_free(void *ptr) {
    @autoreleasepool { (void)CFBridgingRelease(ptr); }
}
