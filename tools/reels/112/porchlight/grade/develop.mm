// Pipe display-referred RGBA from ffmpeg in, same format out.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#include <vector>
#include <cstdio>
#include <cstdlib>
struct Setting {float hue,grade,green,aura; unsigned mode,index;};
int main(int argc,char **argv){@autoreleasepool{
  if(argc!=9){fprintf(stderr,"usage: develop shader width height hue grade green aura mode\n");return 1;}
  int w=atoi(argv[2]),h=atoi(argv[3]); size_t size=size_t(w)*h*4;
  Setting s={(float)atof(argv[4]),(float)atof(argv[5]),(float)atof(argv[6]),(float)atof(argv[7]),(unsigned)atoi(argv[8]),0};
  id<MTLDevice> d=MTLCreateSystemDefaultDevice(); if(!d)return 2;
  id<MTLCommandQueue> queue=[d newCommandQueue];
  NSError* err=nil;
  NSString *src=[NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[1]] encoding:NSUTF8StringEncoding error:&err];
  id<MTLLibrary> lib=[d newLibraryWithSource:src options:nil error:&err];
  if(!lib){NSLog(@"%@",err);return 3;}
  id<MTLComputePipelineState> pipe=[d newComputePipelineStateWithFunction:[lib newFunctionWithName:@"develop"] error:&err];
  if(!pipe){NSLog(@"%@",err);return 4;}
  auto desc=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm width:w height:h mipmapped:NO];
  desc.usage=MTLTextureUsageShaderRead|MTLTextureUsageShaderWrite;
  desc.storageMode=MTLStorageModeShared;
  id<MTLTexture> orig=[d newTextureWithDescriptor:desc],fine=[d newTextureWithDescriptor:desc],wide=[d newTextureWithDescriptor:desc],out=[d newTextureWithDescriptor:desc];
  MPSImageGaussianBlur *small=[[MPSImageGaussianBlur alloc] initWithDevice:d sigma:1.7*w/1080.];
  MPSImageGaussianBlur *large=[[MPSImageGaussianBlur alloc] initWithDevice:d sigma:15*w/1080.];
  small.edgeMode=MPSImageEdgeModeClamp;large.edgeMode=MPSImageEdgeModeClamp;
  std::vector<unsigned char> bytes(size);
  auto region=MTLRegionMake2D(0,0,w,h);
  while(1){@autoreleasepool {
    auto count=fread(bytes.data(),1,size,stdin);if(count==0)break;if(count!=size)return 5;
    [orig replaceRegion:region mipmapLevel:0 withBytes:bytes.data() bytesPerRow:w*4];
    auto cb=[queue commandBuffer];
    [small encodeToCommandBuffer:cb sourceTexture:orig destinationTexture:fine];
    [large encodeToCommandBuffer:cb sourceTexture:orig destinationTexture:wide];
    auto enc=[cb computeCommandEncoder];
    [enc setComputePipelineState:pipe];
    [enc setTexture:orig atIndex:0];[enc setTexture:fine atIndex:1];[enc setTexture:wide atIndex:2];[enc setTexture:out atIndex:3];
    Setting shot=s;
    // Negative grade parameter enables the 30 s editorial animation.
    if(s.grade<0){const float v=std::min(1.f,(float)s.index/75.f);shot.grade=-s.grade*v;shot.green*=v;shot.aura*=v;}
    [enc setBytes:&shot length:sizeof(shot) atIndex:0];
    [enc dispatchThreads:MTLSizeMake(w,h,1) threadsPerThreadgroup:MTLSizeMake(16,16,1)];
    [enc endEncoding];[cb commit];[cb waitUntilCompleted];
    if(cb.error){NSLog(@"%@",cb.error);return 6;}
    [out getBytes:bytes.data() bytesPerRow:w*4 fromRegion:region mipmapLevel:0];
    if(fwrite(bytes.data(),1,size,stdout)!=size)return 7;
    s.index++;
  }}
  fprintf(stderr,"Developed %u frames on %s\n",s.index,d.name.UTF8String);
  return 0;
}}
