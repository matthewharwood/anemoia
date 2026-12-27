// Conform six 24p motion clips to a single 720-frame negative. Correct three
// abrupt provider exposure / focus changes using adjacent moving film frames.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#include <vector>
#include <cstdio>
#include <cmath>
#include <array>
#include <algorithm>
struct Timing { int shot, frame;};
constexpr int W=768,H=1344, N=4*W*H;
int main(int argc,char **argv){@autoreleasepool{
    if(argc!=2)return 1;
    id<MTLDevice> d=MTLCreateSystemDefaultDevice();
    id<MTLCommandQueue> queue=[d newCommandQueue];
    NSError *err=nil;
    auto src=[NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[1]] encoding:NSUTF8StringEncoding error:&err];
    auto library=[d newLibraryWithSource:src options:nil error:&err];if(!library){NSLog(@"%@",err);return 2;}
    auto pipe=[d newComputePipelineStateWithFunction:[library newFunctionWithName:@"joinFilm"] error:&err];
    if(!pipe){NSLog(@"%@",err);return 3;}
    auto desc=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm width:W height:H mipmapped:NO];
    desc.usage=MTLTextureUsageShaderRead|MTLTextureUsageShaderWrite;desc.storageMode=MTLStorageModeShared;
    id<MTLTexture> a=[d newTextureWithDescriptor:desc],b=[d newTextureWithDescriptor:desc],af=[d newTextureWithDescriptor:desc],bf=[d newTextureWithDescriptor:desc],dst=[d newTextureWithDescriptor:desc],raw=[d newTextureWithDescriptor:desc];
    auto region=MTLRegionMake2D(0,0,W,H);
    std::vector<unsigned char> frames(size_t(N)*124),result(N);
    int counter=0;
    for(int shot=1; shot<=6; shot++){
      if(fread(frames.data(),1,frames.size(),stdin)!=frames.size()){fprintf(stderr,"Truncated shot %d\n",shot);return 4;}
      int in=0;
      int pivot=shot==3?81:(shot==4?94:5);
      auto blur=[[MPSImageGaussianBlur alloc] initWithDevice:d sigma:shot==1?19.f:(shot==3?13.5f:5.f)];
      blur.edgeMode=MPSImageEdgeModeClamp;
      for(int f=0;f<124;++f){@autoreleasepool{
        bool skip=(shot==2&&f>=98&&f<=118&&((f-98)%4==0))||
                  (shot==3&&f>=94&&((f-94)%4==0))||
                  (shot==4&&f>=101&&((f-101)%3==0))||
                  (shot==5&&(f==97||f==121));
        if(skip)continue;
        auto output=frames.data()+f*N;
        bool patch=(shot==1&&f>=5&&f<=46)||(shot==3&&f>=73&&f<=89)||(shot==4&&f>=88&&f<=103);
        if(patch){
          int left=std::min(f,pivot-1),right=std::max(f,pivot);
          if(shot==1){left=4;right=5;}
          [a replaceRegion:region mipmapLevel:0 withBytes:frames.data()+left*N bytesPerRow:W*4];
          [b replaceRegion:region mipmapLevel:0 withBytes:frames.data()+right*N bytesPerRow:W*4];
          [raw replaceRegion:region mipmapLevel:0 withBytes:output bytesPerRow:W*4];
          auto cb=[queue commandBuffer];
          [blur encodeToCommandBuffer:cb sourceTexture:a destinationTexture:af];
          [blur encodeToCommandBuffer:cb sourceTexture:b destinationTexture:bf];
          auto enc=[cb computeCommandEncoder];
          [enc setComputePipelineState:pipe];[enc setTexture:a atIndex:0];[enc setTexture:b atIndex:1];
          [enc setTexture:af atIndex:2];[enc setTexture:bf atIndex:3];[enc setTexture:dst atIndex:4];[enc setTexture:raw atIndex:5];
          Timing t={shot,f};[enc setBytes:&t length:sizeof(t) atIndex:0];
          [enc dispatchThreads:MTLSizeMake(W,H,1) threadsPerThreadgroup:MTLSizeMake(16,16,1)];
          [enc endEncoding];[cb commit];[cb waitUntilCompleted];if(cb.error)return 7;
          [dst getBytes:result.data() bytesPerRow:W*4 fromRegion:region mipmapLevel:0];
          output=result.data();
        }
        if(fwrite(output,1,N,stdout)!=N)return 5;
        in++;counter++;
      }}
      fprintf(stderr,"%d  %3d frames, exclusive out %3d\n",shot,in,counter);
    }
    return counter==720?0:6;
}}
