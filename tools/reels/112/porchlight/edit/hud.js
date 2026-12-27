// Porchlight / 1080 x 1920. All coordinates are in delivery pixels.
// Negative space stays open around the object, the guide and both faces.
const c=document.querySelector('canvas'),g=c.getContext('2d')
const ink='#102f2c',tie='#ec9e91',paper='#fff8de',gold='#fada9b',muted='#ece5c4',brass='#cd9757'
const pi=Math.PI,tau=pi*2
const sat=u=>Math.max(0,Math.min(1,u)),ease=x=>sat(x)**2*(3-2*sat(x)),ramp=(t,a,b)=>ease((t-a)/(b-a))
const gate=(t,a,b,f=.20)=>ramp(t,a,a+f)*ramp(t,b,b-f),mix=(a,b,k)=>a+(b-a)*k
function at(x,y,s,a,fn){
 if(a<=.001||s<=.001)return
 g.save();g.translate(x,y);g.scale(s,s);g.globalAlpha*=sat(a);fn();g.restore()
}
function shadow(k=12,colour='rgba(0,14,10,.85)',dy=3){g.shadowColor=colour;g.shadowOffsetY=dy;g.shadowBlur=k}
function gradient(x,y,r,c1,c2){let gr=g.createRadialGradient(x,y,0,x,y,r);gr.addColorStop(0,c1);gr.addColorStop(1,c2);return gr}
function aura(x,y,rx,ry,colour='rgba(8,21,19,.84)',a=1){
 at(x,y,1,a,()=>{g.scale(rx,ry);g.fillStyle=gradient(0,0,1,colour,'rgba(1,8,5,0)');g.fillRect(-1,-1,2,2)})
}
function line(d,col=paper,w=2,fill=null){
 const p=new Path2D(d)
 if(fill){g.fillStyle=fill;g.fill(p)}
 if(col&&w){g.strokeStyle=col;g.lineWidth=w;g.stroke(p)}
}
function arc(x,y,r,c,w=2,start=0,end=tau){
 g.beginPath();g.arc(x,y,r,start,end);g.lineWidth=w;g.strokeStyle=c;g.stroke()
}
function dot(x,y,r,c){g.beginPath();g.arc(x,y,r,0,tau);g.fillStyle=c;g.fill()}
function type(s,x,y,font,size,colour=paper,spacing=0,align='left'){
 g.save();g.font=size+'px '+font;g.fillStyle=colour;g.letterSpacing=spacing+'px';g.textAlign=align
 shadow(9,'rgba(3,15,8,.97)',2);g.fillText(s,x,y)
 g.shadowBlur=2;g.shadowOffsetY=1;g.globalAlpha*=.42;g.fillText(s,x,y);g.restore()
}
function star(x,y,s,col=gold,a=1){
 at(x,y,s,a,()=>line('M0 -11 Q1 -1 7 0 Q1 1 0 11 Q-1 1 -7 0 Q-1 -1 0 -11Z',null,0,col))
}
function wings(x,y,s,t){
 at(x,y,s,1,()=>{
   for(let sign of [-1,1]){
     g.save();g.scale(sign*(.9+.10*Math.sin(t*6)),1)
     line('M0 5 C1 -4 10 -14 17 -11 C19 -6 14 0 8 3 C18 2 11 15 4 10 Z',paper,1.3,'#ffcc69')
     line('M1 3L14 -8 M2 5L8 7',brass,1.4)
     dot(11,-6,2.7,ink);dot(11,-6,1.1,paper)
     line('M0 -2 Q0 -8 5 -12',gold,1.45);g.restore()
   }
   line('M0 -3 L0 10',paper,2.25)
 })
}
function jar(t,filled=0){
 const lit=filled>.05
 if(lit)aura(-1,4,46,51,'rgba(247,155,33,.58)',filled)
 line('M-19 -24 Q-17 -17 -23 -13 Q-26 -10 -25 1 L-24 27 Q-24 32 -17 33 Q0 36 17 33 Q24 32 24 27 L25 -8 Q25 -14 20 -17 L19 -24',paper,3,'rgba(195,231,209,.13)')
 line('M-17 -10 L-17 13 M-17 19 L-17 23 M-18 26 Q1 30 18 26',paper,1.65)
 line('M-20 -31 Q0 -36 20 -31 L20 -24 Q0 -20 -20 -24Z',gold,2.4,'#93643e')
 line('M-21 -32 Q0 -28 20 -32 M-20 -19 Q1 -15 20 -19',paper,1.7)
 line('M-17 -21 Q-36 -18 -30 -26 Q-28 -28 -17 -23 Q-8 -31 -6 -27 Q-3 -20 -17 -21 L-28 -6 L-25 -17 L-35 -13 Z','#ffcab8',1.15,tie)
 if(lit)at(0,3,.99,filled,()=>{wings(0,0,1,t);star(12,14,.39)})
}
function lens(){
 line('M5 7 L26 29 M10 4 L30 25 Q32 31 26 29',brass,3.1,brass)
 dot(-7,-8,21,'#326057');arc(-7,-8,22,gold,3);arc(-7,-8,18,brass,1.5)
 arc(-7,-8,13,paper,2.4,3.4,4.65);star(-1,-5,.76,paper)
}
function windowPane(){
 dot(0,0,38,gradient(0,0,39,'#f2aa59','rgba(83,84,24,0)'))
 line('M-23 25V-22Q0 -37 23 -22 V25Z',paper,2.45,'#f9bc65')
 line('M0 -27V25 M-23 0H23',ink,3.4)
 line('M-32 28H32 M-27 33H27 M-28 -25Q0 -44 28 -25',gold,2.65)
 line('M-23 -21Q-16 -14 -20 -3L-22 6 M23 -21Q16 -14 20 -3L22 6',paper,2.1)
}
function medallion(active,icon,gleam=0){
 g.save();shadow(13,'rgba(5,16,9,.74)',4)
 dot(0,0,53,gradient(0,-18,77,active?'rgba(40,77,62,.95)':'rgba(28,57,51,.92)','rgba(5,28,26,.97)'))
 g.restore()
 arc(0,0,52.5,active?gold:'#b5b199',active?2.85:1.6)
 arc(0,0,47.6,active?'rgba(243,201,132,.48)':'rgba(228,214,171,.25)',1.25)
 if(active){
  for(let z of [-1,1]){g.save();g.scale(z,1)
    line('M-2 -60 C-33 -58 -58 -36 -61 -4 M-60 -15 Q-68 -19 -65 -28 Q-59 -23 -60 -15 M-55 -28 Q-61 -36 -55 -42 Q-50 -34 -55 -28',gold,1.6)
    line('M-43 40 Q-26 59 0 59',gold,1.5)
    g.restore()
  }
  star(0,-60,1.04);star(0,58,.77);dot(32,49,1.75,gold);dot(-32,49,1.75,gold)
 }
 if(gleam>0){g.save();shadow(10,'#ffca71',0);arc(0,0,59,gold,3.6,-pi/2,-pi/2+tau*sat(gleam));g.restore()}
 icon()
}
function tap(x,y,t0,t){
 const m=(t-t0)/.53
 if(m<0||m>1)return
 at(x,y,1,Math.sin(pi*m),()=>{arc(0,0,32+40*m,paper,2.4);dot(0,0,8.5*(1-m),paper)})
}
function note(t,start,end,x,y,top,big,lite=0){
 const a=gate(t,start,end,.23)
 at(x+mix(16,0,ramp(t,start,start+.32)),y,1,a,()=>{
   aura(145,-20,503,152,'rgba(6,23,19,.78)')
   if(top)type(top,0,-34,'mono',25,gold,3.8)
   type(big,0,top?24:17,'wood',lite?48:54,paper,.2)
 })
}
function sweep(t){
 const a=gate(t,14.74,17.57,.26)
 at(118,1430,1,a,()=>{
   let p=ramp(t,15.16,15.96),q=ramp(t,16.31,17.38)
   function mark(v){return [55*Math.sin(pi*.7*v)-16*v,-v*373]}
   g.save();shadow(6,'rgba(14,30,17,.97)',2)
   g.lineWidth=2.6;g.strokeStyle=paper;g.setLineDash([1,12]);g.beginPath()
   for(let j=0;j<72;j++){let [x,y]=mark(j/71);g.lineTo(x,y)}
   g.stroke();g.setLineDash([])
   let [x,y]=mark(1)
   line('M'+(x-15)+' '+(y+25)+' L'+x+' '+y+' L'+(x+22)+' '+(y+18),paper,4.4)
   for(let v of [p,q]){
    if(v>0&&v<1){
      let [x,y]=mark(v)
      at(x,y,1,.9*Math.sin(pi*v),()=>{dot(0,0,25,'rgba(255,255,232,.22)');arc(0,0,24,paper,3);dot(0,0,8,gold)})
      for(let j=1;j<10;j++){let [xx,yy]=mark(Math.max(0,v-j*.018));at(xx,yy,1,(1-j/10)*Math.sin(pi*v),()=>dot(0,0,5,paper))}
    }
   }
   g.restore()
 })
}
