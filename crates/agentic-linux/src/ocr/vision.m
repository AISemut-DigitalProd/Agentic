#import <Vision/Vision.h>
#import <ImageIO/ImageIO.h>

typedef void (*EmitLine)(void *, const char *, int, int, int, int);

// Synchronous. The callback copies the UTF-8 string before the pool drains.
int mochi_vision_text(const char *path, void *context, EmitLine emit) {
    @autoreleasepool {
        NSURL *url = [NSURL fileURLWithFileSystemRepresentation:path isDirectory:NO relativeToURL:nil];
        CGImageSourceRef source = CGImageSourceCreateWithURL((__bridge CFURLRef)url, NULL);
        if (!source) return 0;
        CGImageRef image = CGImageSourceCreateImageAtIndex(source, 0, NULL);
        CFRelease(source);
        if (!image) return 0;
        CGFloat w = CGImageGetWidth(image), h = CGImageGetHeight(image);
        VNImageRequestHandler *handler = [[VNImageRequestHandler alloc] initWithCGImage:image options:@{}];
        CGImageRelease(image);
        VNRecognizeTextRequest *request = [VNRecognizeTextRequest new];
        // Interactive screenshots need low latency. The Accurate model can stall
        // during device-specific compilation before returning an e5rt error.
        request.recognitionLevel = VNRequestTextRecognitionLevelFast;
        request.usesLanguageCorrection = NO;
        if (![handler performRequests:@[request] error:NULL]) return 0;
        for (VNRecognizedTextObservation *line in request.results) {
            NSString *text = [line topCandidates:1].firstObject.string;
            if (!text.length) continue;
            // Vision uses normalized coordinates with the origin at bottom left.
            CGRect box = line.boundingBox;
            emit(context, text.UTF8String, floor(w * CGRectGetMinX(box)),
                 floor(h * (1 - CGRectGetMaxY(box))), ceil(w * CGRectGetMaxX(box)),
                 ceil(h * (1 - CGRectGetMinY(box))));
        }
        return 1;
    }
}
