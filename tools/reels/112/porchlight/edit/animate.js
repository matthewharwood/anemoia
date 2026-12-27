function draw(t){
 g.clearRect(0,0,c.width,c.height);g.lineCap='round';g.lineJoin='round'
 const got=gate(t,4.33,26.15,.28),pack=gate(t,6.32,10.28,.35),filled=ramp(t,17.66,18.05)
 const spread=ramp(t,6.25,6.73)*(1-ramp(t,9.90,10.39))
 const tapin=ramp(t,7.95,8.40), give=ramp(t,24.94,25.52),take=ramp(t,5.66,6.11)
 const complete=gate(t,27.24,30.5,.45)
 const cx=131+spread*157,cy=1526-24*spread
 at(0,0,1,got,()=>{
   g.translate(76,1526);g.scale(1.09,1.09);g.translate(-76,-1526)
   aura(108,1528,383+240*pack,172+128*pack,'rgba(7,27,22,.62)',.84)
   at(0,0,1,pack,()=>{
     aura(244,1530,643,286,'rgba(3,16,14,.78)')
     type('POCKETS',77,1379,'mono',28,gold,5)
     line('M250 1370 L483 1370',gold,1.5);star(483,1370,.79)
     at(131,cy,1,1,()=>medallion(false,lens))
     at(444,cy,1,.85,()=>{
       dot(0,0,53,'rgba(8,31,23,.69)');g.setLineDash([3,9]);arc(0,0,51.5,muted,2.25);g.setLineDash([])
       line('M-10 0 L0 -10 L10 0 L0 10Z',muted,1.75)
     })
     type('Nella’s jar',78,1640,'wood',53,paper,.1)
     star(337,1623,.64,gold)
     let switched=ramp(t,8.33,8.58)
     at(367,0,1,1-switched,()=>type('Tap to equip',0,1638,'sans',38,gold,.1))
     at(367,0,1,switched,()=>type('Equipped',0,1638,'sans',38,gold,.1))
   })
   note(t,4.35,6.28,224,cy,'PORCHLIGHT','Take the jar')
   note(t,10.38,12.48,224,cy,'EMPTY JAR','Follow her',1)
   note(t,12.57,14.79,224,cy,'','Wait for folded wings',1)
   note(t,14.81,17.5,224,cy,'','Swipe up')
   let pop=1+.15*spread+.1*Math.sin(tapin*pi)+.12*Math.sin(filled*pi)
   let release=ramp(t,25.41,25.88)
   at(cx,cy-27*release,pop*(1-.22*release),1-release,()=>{
      if(filled)aura(0,0,115,115,'rgba(244,176,66,.46)',filled)
      medallion(true,()=>jar(t,filled),Math.max(0,tapin*(1-ramp(t,8.61,8.90)),take*(1-ramp(t,6.11,6.33)),give))
   })
   tap(cx,cy,5.60,t);tap(cx,cy,8.05,t);tap(cx,cy,24.91,t)
   sweep(t)
   note(t,18.04,20.66,224,cy,'NELLA’S JAR','Butterfly caught',1)
   note(t,20.84,23.23,224,cy,'','Return to Nella',1)
   note(t,23.38,25.60,224,cy,'','Give her the jar',1)
 })
 at(0,0,1,complete,()=>{
   let u=ramp(t,27.17,28.06)
   const yy=1537+(1-u)*22
   aura(234,yy,620,230,'rgba(4,22,19,.89)')
   at(137,yy,1+.1*Math.sin(u*pi),1,()=>{
     aura(0,0,121,126,'rgba(250,182,88,.42)');medallion(true,windowPane)
   })
   type('QUEST COMPLETE',235,yy-23,'mono',25,gold,3.5)
   type('Porchlight',233,yy+48,'wood',64,paper,.2)
   for(let j=0;j<8;j++){
      let p=sat((t-27.24-j*.078)/1.31)
      if(p>0&&p<1)star(72+j*63+12*Math.sin(j+p*4),yy-67-p*(42+55*(j%3)),(.43+.23*(j%2))*Math.sin(pi*p),gold,.95)
   }
 })
}
window.draw=draw
