// First Catch. Rest-space detail, skin, flint and wet copper.
// Linear scene values enter the existing atmosphere, lens and display transform.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings as view_bindings,
};
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> params: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var detail: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var detail_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var grain: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var grain_s: sampler;

fn wire(d:f32,r:f32)->f32 {return 1.-smoothstep(r,r+max(0.00045,fwidth(d)*0.71),abs(d));}
fn leaf(p:vec2<f32>)->f32 {
    let stem=wire(p.y-0.043*sin(80.*p.x)*p.x,0.00053);
    let x=fract((p.x+0.016)/0.032)*0.032-0.016;
    let dy=abs(p.y)-x*0.63-0.0043;
    let d=length(vec2(x*0.215,dy));
    let petals=(1.-smoothstep(0.00108,0.0026,d))*smoothstep(-0.006,0.,x);
    return max(stem,max(wire(dy,0.00024)*smoothstep(-0.008,-0.004,x)*(1.-smoothstep(0.002,0.007,x)),petals));
}
// These landmarks are measured in millimetres on the two Tripo-derived
// meshes in their bind pose. The left leg has mirrored x coordinates.
// The hand instances both keep the right-hand coordinates. Use the same
// math on the web, with no additional texture fetches or render passes.
fn fingertip(resting:vec3<f32>,is_hand:bool,footprint:f32) -> vec4<f32> {
    if ((is_hand && resting.y<0.071) || (!is_hand && (resting.y>0.055 || resting.z > -0.088))) {
        return vec4(0.);
    }
    let m:vec3<f32> = 1000.*resting;
    var offset:vec2<f32> = vec2(abs(m.x),-m.z);
    var scale:vec2<f32> = vec2(1.);
    var level:f32 = 0.;
    var distance_joint:f32 = 0.;
    if (is_hand) {
        offset=m.xy;
        if (m.x < -44.) {
            let tip:vec2<f32> = m.xy-vec2(-69.,99.);
            offset=vec2(0.795*tip.x+0.606*tip.y,0.795*tip.y-0.606*tip.x);
            scale=vec2(5.77,6.89);
            level=m.z+7.;
            distance_joint=offset.y+16.;
        } else if (m.x < -14.) {
            offset=m.xy-vec2(-28.,168.72);
            scale=vec2(4.91,6.73);
            level=m.z-0.42;
            distance_joint=m.y-153.;
        } else if (m.x < 8.) {
            offset=m.xy-vec2(-2.29,180.62);
            scale=vec2(5.14,6.55);
            level=m.z+0.43;
            distance_joint=m.y-161.;
        } else if (m.x < 33.) {
            offset=m.xy-vec2(21.33,166.92);
            scale=vec2(4.81,6.43);
            level=m.z+2.9;
            distance_joint=m.y-151.;
        } else {
            offset=m.xy-vec2(46.23,138.55);
            scale=vec2(3.79,5.26);
            level=m.z+4.;
            distance_joint=m.y-130.;
        }
    } else {
        if (abs(m.x) < 92.) {
            offset=offset-vec2(77.,170.1);
            scale=vec2(8.65,6.68);
            level=m.y-18.;
        } else if (abs(m.x) < 112.) {
            offset=offset-vec2(102.,164.1);
            scale=vec2(5.65,4.57);
            level=m.y-11.;
        } else if (abs(m.x) < 128.) {
            offset=offset-vec2(120.,157.9);
            scale=vec2(4.94,3.84);
            level=m.y-8.;
        } else if (abs(m.x) < 143.6) {
            offset=offset-vec2(135.,144.73);
            scale=vec2(4.43,3.61);
            level=m.y-8.;
        } else {
            offset=offset-vec2(148.12,128.1);
            scale=vec2(3.48,3.59);
            level=m.y-5.68;
        }
        distance_joint=offset.y+scale.y*2.68;
    }
    let q:vec2<f32> = offset/scale;
    let shape:vec2<f32> = abs(vec2(q.x*(1.+0.043*q.y),q.y+0.115*q.x*q.x));
    let d:f32 = pow(dot(shape*shape,shape),0.33333333);
    let blur:f32 = clamp(0.54*footprint/scale.y,0.047,0.33);
    let top:f32 = smoothstep(0.6,3.15,level);
    let plate:f32 = top*(1.-smoothstep(0.91-blur,0.94+blur,d));
    let border:f32 = top*(1.-smoothstep(0.048,0.212+blur,abs(d-1.023)));
    let end_tip:f32 = smoothstep(0.69-blur,0.742+blur,q.y+0.135*q.x*q.x);
    let light:f32 = 0.48*exp(-18.*(q.x-0.349)*(q.x-0.349)-1.8*(q.y-0.23)*(q.y-0.23));
    let crease:f32 = distance_joint-0.027*offset.x*offset.x;
    let folds:f32 = (1.-smoothstep(0.24,1.41,abs(crease)))*top*(1.-smoothstep(0.47,1.25,abs(q.x)));
    return vec4(plate,border,end_tip+light,folds);
}
fn cuticle(color_in:vec3<f32>,nails:vec4<f32>,rim_light:f32,light_power:f32) -> vec3<f32> {
    let bed:vec3<f32> = color_in*vec3(1.12,1.1,1.27)+vec3(0.061,0.026,0.017);
    let edge:vec3<f32> = vec3(1.,0.908,0.712)*(0.133+0.274*light_power+0.141*rim_light);
    let out_color:vec3<f32> = mix(color_in,bed+edge*nails.z,nails.x);
    return out_color*(1.-nails.y*0.341-nails.w*0.16);
}
// Model small changes in transmitted colour over the knuckles, instep
// and wrist. Evaluate in undeformed coordinates so the details never slide.
fn soft_ridge(x:f32) -> f32 {
    return 1.-smoothstep(0.,1.,abs(x));
}
fn dermal_tint(resting:vec3<f32>,is_hand:bool) -> vec3<f32> {
    let p:vec3<f32>=resting*1000.;
    var cleft:f32=0.;
    var ridge:f32=0.;
    var blush:f32=0.;
    if (is_hand) {
        let dorsal:f32=smoothstep(-1.,9.,p.z);
        let palm:f32=(1.-smoothstep(60.,95.,p.y))*smoothstep(-5.,37.,p.y);
        let tend:f32=p.x-0.11*p.y;
        ridge=dorsal*palm*(soft_ridge((tend+11.)/3.37)+0.84*soft_ridge((tend-7.)/3.49)+0.49*soft_ridge((tend+27.)/3.9));
        let base:f32=smoothstep(63.,86.,p.y)*(1.-smoothstep(97.,119.,p.y));
        let furrows:f32=soft_ridge((p.x+15.)/4.8)+soft_ridge((p.x-6.)/4.4)+soft_ridge((p.x-27.)/4.5);
        cleft=0.46*furrows*base+0.19*soft_ridge((p.y+3.-0.12*p.x)/1.6);
        blush=0.5*base+0.28*smoothstep(110.,170.,p.y)+0.44*soft_ridge((p.y-127.)/5.3);
    } else {
        let t:f32=-p.z;
        let x:f32=abs(p.x);
        let instep:f32=smoothstep(13.,42.,p.y)*(1.-smoothstep(67.,121.,p.y));
        let mid:f32=smoothstep(25.,72.,t)*(1.-smoothstep(104.,136.,t));
        let ridge1:f32=soft_ridge((x+0.157*t-102.)/3.1);
        let ridge2:f32=soft_ridge((x-0.042*t-96.)/2.9);
        let ridge3:f32=soft_ridge((x-0.24*t-91.)/2.8);
        ridge=instep*mid*(ridge1*1.25+ridge2+ridge3*0.63);
        let between:f32=soft_ridge((x-92.)/5.2)+soft_ridge((x-111.6)/5.1)+soft_ridge((x-128.8)/4.8)+soft_ridge((x-142.6)/3.9);
        let angle_toes:f32=t+0.50*(x-77.);
        cleft=between*smoothstep(127.,157.,angle_toes)*(1.-smoothstep(26.,41.,p.y));
        cleft+=0.67*(1.-smoothstep(4.,17.,p.y));
        blush=0.5*soft_ridge((t-112.)/26.)+0.63*soft_ridge((p.y-446.)/42.);
    }
    return vec3(1.)+vec3(0.13,0.157,0.156)*ridge-vec3(0.49,0.54,0.56)*cleft+vec3(0.124,-0.023,-0.064)*blush;
}
fn skin_light(light_in:vec3<f32>,normal_ws:vec3<f32>,to_eye:vec3<f32>,fleck:f32,pigment_grain:f32) -> vec3<f32> {
    let sun_dir:vec3<f32>=normalize(vec3(0.65,0.81,-0.47));
    let half_dir:vec3<f32>=normalize(to_eye+sun_dir);
    let key_strength:f32=clamp(dot(sun_dir,normal_ws),0.,1.);
    let up_light:f32=clamp(normal_ws.y+0.11,0.,1.);
    let gloss:f32=clamp(dot(half_dir,normal_ws),0.,1.);
    let pearl:f32=pow(gloss,34.)+0.64*pow(gloss,126.);
    let reflected:f32=pow(clamp(dot(normal_ws,to_eye),0.,1.),11.);
    let flesh:vec3<f32>=mix(vec3(0.718,0.73,0.874),vec3(1.07,1.145,1.14),key_strength);
    let softness:f32=1.+clamp(0.44*pigment_grain,-0.106,0.096);
    let oil:vec3<f32>=vec3(1.,0.94,0.815)*pearl*(0.07+0.168*fleck)+vec3(0.073,0.073,0.055)*reflected*up_light;
    return (light_in*flesh+oil)*softness;
}
@fragment
fn fragment(v: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var p=pbr_input_from_standard_material(v,front);
    var result:FragmentOutput;
    var rest=vec3(0.);
    @if(VERTEX_COLORS) {
        rest=(v.color.rgb-vec3(0.50,0.26,0.43))/vec3(0.31,0.32,0.31);
        p.material.base_color=vec4(p.material.base_color.rgb/max(v.color.rgb,vec3(0.001)),1.);
    }
    let kind=i32(params.x);
    let pos=v.world_position.xyz;
    let V=normalize(p.V);
    // The two hands share a right-hand bind. Correct the shading normal
    // on the mirrored instance before computing the grazing reflection.
    let n0=normalize(v.world_normal);
    let n=select(n0,-n0,kind<=3 && dot(n0,V)<0.);
    if kind<=3 && dot(p.N,V)<0.{p.N=-p.N;}
    let rim=1.-clamp(dot(n,V),0.,1.);
    let surface=p.material.base_color.rgb;
    if kind==6{
        // Refract the live opaque pass. The nearest surface of this hollow
        // jar stays in front of the wings, with fingers on either side.
        let r=reflect(-V,n);
        let facing=1.-rim;
        let edge=pow(rim,1.66);
        let bevel=smoothstep(0.066,0.076,rest.y)+1.-smoothstep(-0.076,-0.069,rest.y);
        let glint=pow(max(0.,dot(r,normalize(vec3(0.35,0.71,-0.32)))),85.);
        let strip=pow(max(0.,dot(normalize(r.xz+0.00001),normalize(vec2(0.78,0.569)))),66.);
        var base=vec3(0.25,0.22,0.19);
        @if(VIEW_TRANSMISSION_TEXTURE) {
            let size=vec2<f32>(textureDimensions(view_bindings::view_transmission_texture));
            let screen=v.position.xy/size;
            let slope=(view_bindings::view.view_from_world*vec4(n,0.)).xy;
            let shift=slope*vec2(size.y/size.x,-1.)*(0.0011+0.0044*edge+0.0023*bevel)*min(v.position.w,4.);
            base=textureSampleLevel(view_bindings::view_transmission_texture,view_bindings::view_transmission_sampler,screen-shift,0.).rgb;
        }
        let flank=1.-smoothstep(0.22,0.667,facing);
        let seam=smoothstep(0.116,0.274,facing)*(1.-smoothstep(0.274,0.356,facing));
        let foot=1.-smoothstep(-0.0731,-0.066,rest.y);
        let lip=1.-smoothstep(0.0002,0.0009,abs(rest.y-0.07395));
        let fold=1.-smoothstep(0.0001,0.0011,abs(rest.y+0.0722));
        let ring=1.-smoothstep(0.00015,0.0012,abs(length(rest.xz)-0.0351));
        let caustic=0.42*lip+0.59*fold+0.36*foot*ring;
        let tint=clamp(0.042+0.18*flank+0.32*seam+0.23*bevel+0.19*foot,0.,0.83);
        let bark=dot(r.xz,vec2(0.848,-0.53));
        let grove=sin(34.*bark+r.y*1.7)+0.27*sin(69.*bark-0.93*r.y);
        let panes=smoothstep(0.861,1.04,grove)*(0.16+0.84*smoothstep(-0.36,0.236,r.y));
        let needle=smoothstep(0.991,1.,dot(normalize(r.xz+0.0001),normalize(vec2(-0.64,0.81))));
        let pearl=pow(max(0.,dot(r,normalize(vec3(-0.75,0.29,-0.55)))),152.);
        let sun=max(0.,dot(r,normalize(vec3(0.73,0.58,-0.389))));
        let heel=exp(-pow(abs(rest.y+0.07455)*744.,2.));
        let cord=exp(-pow(abs(rest.y+0.0701)*1260.,2.));
        let collar=exp(-pow(abs(rest.y-0.0711)*1054.,2.));
        let through=mix(base,vec3(0.099,0.057,0.034),tint)*(1.-0.41*heel-0.22*collar-0.27*seam);
        let gold=vec3(1.155,0.829,0.667)*(0.025+1.58*pow(rim,5.6)+0.14*edge+0.142*bevel+
            caustic+1.18*glint+0.223*strip+0.64*cord);
        let high=vec3(0.84,0.76,0.67)*(panes*(0.057+0.26*flank)+needle*0.29+pearl*0.43+
            0.91*pow(sun,90.)+4.62*pow(sun,427.));
        result.color=vec4(through+gold+high,0.32);
        return result;
    }
    var complexion=0.;
    var socket=0.;
    var yarn=0.;
    var spec=0.;
    var palm=0.;
    var crease=0.;
    var knuckles=0.;
    var fleck_bump=0.;
    let pixel_mm=1000.*length(fwidth(rest));
    if kind==4||kind==5 {
        let left=kind==4;
        let ratio=rest/select(1.718,1.885,left);
        let uv=vec2(0.5+ratio.x*5.,(1.-ratio.y)*5.);
        let head=(ratio.xy-select(vec2(0.001,0.903),vec2(0.004,0.92),left))/vec2(0.046,0.057);
        complexion=(1.-smoothstep(0.80,1.09,length(head)))*smoothstep(0.022,0.048,ratio.z);
        let bridge=select(vec2(0.499,0.419),vec2(0.523,0.328),left);
        let center=bridge+vec2(sign(uv.x-bridge.x)*0.091,0.);
        let eye=uv-center;
        socket=1.-smoothstep(0.75,1.18,length(eye/vec2(0.046,0.021)));
        let blink=params.w;
        let lid=(1.-smoothstep(-0.025,-0.019,eye.y-0.045*blink))*socket*blink;
        var scan=textureSampleLevel(detail,detail_s,uv,0.).rgb;
        let closed=textureSampleLevel(detail,detail_s,vec2(uv.x,center.y-0.026+0.28*eye.y),0.).rgb;
        scan=mix(scan,closed,lid);
        let lip=uv-select(vec2(0.497,0.596),vec2(0.524,0.502),left);
        let form=1.-smoothstep(0.022,0.074,abs(lip.x)*(1.+0.37*params.z));
        let open=(1.-smoothstep(0.,0.0034,abs(lip.y-0.001-0.0023*params.y)-params.y*0.012*form))*smoothstep(0.02,0.23,params.y)*form;
        scan=mix(scan,vec3(0.032,0.011,0.014),open);
        let raw=mix(surface,scan,complexion);
        let skin=smoothstep(-0.01,0.058,raw.g-raw.b)*smoothstep(-0.065,0.062,raw.g-0.45*raw.r);
        let grain_uv=ratio.xy+ratio.z*vec2(0.56,0.81);
        let hide=sqrt(textureSampleLevel(grain,grain_s,fract(grain_uv*5.69),0.).r)-0.26;
        let bodice=smoothstep(0.54,0.592,ratio.y)*(1.-smoothstep(0.735,0.763,ratio.y))*(1.-smoothstep(0.084,0.105,abs(ratio.x)));
        let dye=mix(vec3(1.),select(vec3(1.175,0.8,1.304),vec3(0.81,0.919,1.17),left),bodice);
        let cloth=raw*vec3(0.81,0.78,1.26)*dye*(1.+hide*0.62);
        let visible=max(smoothstep(0.739,0.77,ratio.y),step(0.12,abs(ratio.x))*smoothstep(0.452,0.472,ratio.y));
        let skin_color=raw*vec3(0.83,0.84,0.92)*(1.+hide*0.27);
        p.material.base_color=vec4(mix(cloth,skin_color,clamp(visible*skin,0.,1.)),1.);
        p.N=normalize(mix(p.N,n,0.151+0.49*complexion));
        spec=(1.-smoothstep(0.002,0.0056,length(eye+vec2(0.006,0.003))))*(1.-blink)*complexion*0.13;
    }
    if kind<=3 {
        let a=pow(abs(n),vec3(4.));
        let weights=a/max(0.001,dot(a,vec3(1.)));
        let uv3=rest*select(8.11,6.2,kind==3);
        let mips=clamp(log2(max(1.,length(fwidth(uv3))*655.)),0.,4.8);
        let pores=dot(weights,sqrt(vec3(
            textureSampleLevel(detail,detail_s,fract(uv3.yz),mips).g,
            textureSampleLevel(detail,detail_s,fract(uv3.xz),mips).g,
            textureSampleLevel(detail,detail_s,fract(uv3.xy),mips).g)));
        let fiber=pores-select(0.434,0.3,kind==3);
        fleck_bump=fiber;
        let tint=sqrt(textureSampleLevel(grain,grain_s,fract(2.8*rest.xy+rest.z*vec2(1.11,0.71)),1.).r)-0.265;
        if kind==1{
            palm=1.-smoothstep(0.034,0.082,distance(params.yzw,pos));
            let pad=rest.y-0.032-0.27*rest.x-8.3*rest.x*rest.x+0.0011*fiber;
            let fold=rest.y-0.055+0.42*rest.x-6.4*rest.x*rest.x-0.00097*fiber;
            let pulse=rest.y-0.11*rest.x+2.44*rest.x*rest.x+0.0014*fiber;
            let side=(1.-smoothstep(-0.017,0.002,rest.z))*(1.-smoothstep(0.016,0.034,abs(rest.x)));
            crease=0.69*side*(0.175*wire(fold,0.00012)+0.102*wire(pad,0.000095)+0.122*wire(pulse,0.00013)+0.081*wire(pulse+0.003,0.00008));
            knuckles=clamp(smoothstep(0.127,0.16,rest.y)+0.71*exp(-8600.*pow(abs(rest.y-0.091),2.))+
                0.64*exp(-5100.*pow(abs(rest.y-0.13),2.)),0.,1.);
        }
        if kind==2{
            knuckles=0.89*smoothstep(0.095,0.19,-rest.z)*(1.-smoothstep(0.049,0.084,rest.y))
                +0.52*exp(-728.*pow(abs(rest.y-0.445),2.));
        }
        let pigment=surface*(1.+clamp(fiber*select(0.88,0.58,kind==3)+0.31*tint,-0.33,0.41));
        p.material.base_color=vec4(pigment*mix(vec3(1.),vec3(1.16,0.865,0.826),knuckles)*(1.-0.89*crease),1.);
        p.N=normalize(mix(n,p.N,select(0.22,0.81,kind==3)));
        let stem=rest.x+0.014*cos(17.*rest.y)+0.002*sin(37.*rest.y);
        let arm=leaf(vec2(0.79*rest.y,stem))*smoothstep(-0.227,-0.169,rest.y)*(1.-smoothstep(-0.037,0.021,rest.y));
        let hem=rest.y-0.638;
        let seam=max(wire(hem-0.0075,0.00127),wire(hem-0.0115,0.00048));
        let embroidery=max(seam,leaf(vec2(rest.x,hem-0.026-0.005*cos(64.*rest.x))));
        yarn=select(select(0.,arm,kind==1),embroidery,kind==3);
    }
    var lit=main_pass_post_lighting_processing(p,apply_pbr_lighting(p)).rgb;
    let key=clamp(dot(n,normalize(vec3(0.59,0.83,-0.53))),0.,1.);
    if kind<=3 {
        let coords=pos.xz+pos.y*vec2(-0.56,0.431);
        let d=0.19*cos(dot(coords,vec2(26.,17.)))+0.17*sin(dot(coords,vec2(-17.,33.)))+0.14*cos(dot(coords,vec2(63.,-33.)));
        let sun=smoothstep(0.105,0.438,d+0.037);
        lit*=vec3(0.72,0.54,0.788)*(0.71+0.34*sun);
        lit+=surface*vec3(0.094,0.064,0.13)+vec3(0.192,0.089,0.08)*rim*rim+vec3(0.14,0.12,0.08)*key*sun*sun;
        let fleck=0.13*cos(dot(coords,vec2(96.,61.)))+0.12*sin(dot(coords,vec2(-64.,138.)));
        let pool=smoothstep(0.18,0.427,d+fleck);
        lit+=vec3(0.54,0.408,0.303)*pool*pow(key,1.31)*(0.42+surface);
        lit+=vec3(0.139,0.043,0.031)*rim*(0.13+0.52*knuckles);
        lit*=mix(vec3(1.),vec3(0.67,0.49,0.46),palm)*(1.-0.29*crease);
        if kind==1||kind==2 {
            let nails=fingertip(rest,kind==1,pixel_mm);
            lit=skin_light(lit,n,V,sun,fleck_bump)*dermal_tint(rest,kind==1);
            lit=cuticle(lit,nails,rim,key*(0.51+0.49*sun));
        }
        lit=mix(lit,vec3(1.05,0.57,0.245)*(0.39+sun+key),yarn*0.91);
    }else if kind==4||kind==5{
        let ink=p.material.base_color.rgb;
        lit=lit*vec3(0.86,0.798,1.065)+ink*vec3(0.128,0.13,0.23);
        lit=mix(lit,ink*vec3(1.19,1.135,1.53),complexion*(0.34+0.56*socket));
        lit+=vec3(1.38,0.56,0.976)*pow(rim,2.3)*(0.042+0.31*key)*(1.-0.79*complexion)+vec3(1.43,1.24,1.31)*spec;
    }else if kind==7{lit+=surface*vec3(0.54,0.28,0.21);}
    else {lit*=vec3(0.86,0.72,0.84);}
    result.color=vec4(lit,0.31);
    return result;
}
