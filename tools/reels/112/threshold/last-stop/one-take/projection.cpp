// Inverse projection for the 24 fps arrival. X,Y in the arrival camera, z toward lens.
// Elliptical sections approximate the shell, jointed neck and tapered optical tentacles.
#include <cmath>
#include <algorithm>
using namespace std;
static inline float ease(float x){x=clamp(x,0.f,1.f);return x*x*(3.f-2.f*x);}
static inline float sq(float x){return x*x;}
static constexpr int W=768,H=1344;
struct UV {float u,v;};
extern "C" void project(float f, UV *cap,UV *head,UV *foot,float *light,const float *section){
    // Body turn leads the heavier shell. Lens distance follows the curved approach.
    float t=ease(f/98.f),yaw=(1-ease((f-6)/89.f))*0.575f;
    float glide=1.f/(1.0f+0.39f*(1.f-t));
    float sx=glide*sqrtf(sq(cosf(yaw))+.43f*sq(sinf(yaw)));
    float sy=glide, xc=296+(1-t)*58+19*sinf(3.141593f*t);
    float yc=575+(1-t)*(-35)+15*sinf(t*3.141593f);
    float phase=1-ease((f-81)/34.f);
    float tilt=-(1-t)*.075f+phase*.009f*sinf(f*.11f);
    float ct=cosf(tilt), st=sinf(tilt);
    float end=1-ease((f-105)/18.f);
    float dir=ease((f+6)/82.f), up=ease((f-14)/80.f);
    float hx=675.f-255*(1-dir)+end*3*sinf(f*.095f);
    float hy=451.f+263*(1-up)+end*(17*sinf(.069f*f)-5*sinf(f*.119f));
    float angle=-.04f*(1-up)+end*(.078f*sinf(f*.056f)-.024f*sinf(f*.105f));
    float ha=cosf(angle),hb=sinf(angle);
    float faceScale=1+.26f*(1-dir)+.04f*sinf(dir*3.141593f);
    float fx=365+(1-t)*(-10)+28*sinf(t*3.141593f);
    float fy=966.f-109*(1-t)+11*sinf(t*3.141593f);
    float footWidth=.602f+.398f*t+.018f*sinf(t*3.141593f);
    for(int y=0;y<H;++y)for(int x=0;x<W;++x){
        int i=y*W+x;
        cap[i]=foot[i]=head[i]={-5,-5};light[i]=1;
        if(y<170||y>1050)continue;
        // Invert a yawed elliptical section at the camera ray. Surface depth gives
        // the parallax of the tight spiral relative to the advancing outer lip.
        float a=((x-xc)*ct+(y-yc)*st)/sx+296.f, b=(-(x-xc)*st+(y-yc)*ct)/sy+575.f;
        if(b>=301&&b<=850){
            int k=(int)b;float rem=b-k;
            float l=section[2*k]*(1-rem)+section[2*k+2]*rem;
            float r=section[2*k+1]*(1-rem)+section[2*k+3]*rem;
            float R=max((r-l)*.5f,1.f),cx=(r+l)*.5f;
            float nx=(a-cx)/R, nz=sqrtf(max(0.f,1.f-nx*nx));
            float rot=atan2f(.72f*sinf(yaw),cosf(yaw));
            float u=cx+R*(nx*cosf(rot)+nz*sinf(rot));
            if(nx>0.f)u=cx+R*(nx+sinf(rot)*(1.f-nx*nx)*(.998f-.24f*nx));

            if(nx< -1||nx>1)u=a;
            cap[i]={u,b};
            float spec=expf(-sq((nx-.22f+.40f*sinf(yaw))*5.f)-sq((b-421.f)*.004f));
            light[i]=1+phase*(.13f*spec-.045f+.055f*nx)+.08f*(1-t)*nz;
        }
        if(y>475) {
            float uu=(x-fx)/footWidth+365;
            float phase2=.065f*uu-.305f*f;
            float dy=phase*(2.6f*sinf(phase2)+1.1f*cosf(phase2*.57f));
            foot[i]={uu,(y-fy+dy)/glide+966};
        }
        // Neck rising from the foot, with broad lower attachment and delayed sway.
        float X=((x-hx)*ha+(y-hy)*hb)/faceScale;
        float Y=(-(x-hx)*hb+(y-hy)*ha)/faceScale;
        float u=675+X,v=451+Y;
        if(Y< -38){
            float bend=sq(clamp((-Y-38.f)/150.f,0.f,1.15f));
            float side=X>0?1.f:-1.f;
            u-=end*bend*((X>0?-9.f:4.f)+9*sinf(.147f*f+side*1.43f+v*.015f));
            v-=end*bend*(7*sinf(.125f*f-side*.81f)-4.f);
        }
        if(Y>42){
            float reach=max(50.f,(fy-10.f-50.f*up-hy)/faceScale-42.f);
            float arc=(Y-42.f)/reach;
            float bend=ease(arc);
            float base=fx+(673-float(365))*footWidth;
            float shift=(base-hx)*up*up;
            float bridge=ease((f-39)/24.f)*ease((Y-42)/120.f);

            u=675+(x-hx-shift*bend)/(faceScale*(1+.38f*(1-up)*bend));
            u+=end*6*sinf(arc*4.4f+.081f*f)*sinf(clamp(arc,0.f,1.f)*3.141593f);
            u=u*ease((Y-42)/25)+(675+X)*(1-ease((Y-42)/25));
            v=493+arc*min(413.f,reach*1.1f);
            // Let the sole roll down onto the path at the same speed as the mantle.
            float sole=966+(y-fy)/glide;
            float across=365+(x-fx)/footWidth;
            float contact=ease((sole-697.f)/199.f)*bridge;
            v+=(sole-v)*contact;
            u+=(across-u)*contact;
            if(arc>1.53f)v=2000;
        }
        head[i]={u,v};
    }
}
