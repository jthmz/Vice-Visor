// One source for the 32px character, F9/F10, the Windows desktop and the site.
// No graphics packages or fonts required. Run with Node 24 from any directory.
const fs = require("node:fs");
const path = require("node:path");
const { deflateSync, crc32 } = require("node:zlib");
const root = path.resolve(__dirname, "..");
const write = (file, bytes) => fs.writeFileSync(path.join(root, file), bytes);
const palette = {
  ".": "00000000", k: "0a0b27", n: "252050", d: "402579", v: "784ec3",
  b: "3c76df", l: "8eaffb", a: "c6e3ff", w: "fffdfc", t: "31eddf",
  c: "a2fffd", e: "189bb5", r: "f42a7c", m: "ff64ad", p: "ffbddb",
  o: "ff9149", y: "ffe455", i: "fff4b9", j: "b32b7d"
};
const colors = Object.fromEntries(Object.entries(palette).map(([key, value]) =>
  [key, Buffer.from(value.length === 6 ? value+"ff" : value, "hex")]));

function sprite(face) {
  const art = Array.from({length:32}, () => Array(32).fill("."));
  const paint = (x,y,c) => {if(x>=0 && y>=0 && x<32 && y<32) art[y][x]=c};
  const span = (y,x,end,c) => {for(let i=x;i<=end;i++) paint(i,y,c)};
  function line(x,y,text) { for (const c of text) { if(c!==" ")paint(x,y,c); x++ } }
  function slices(y, rows) {
    for (const [left,right,color] of rows) span(y++,left,right,color);
  }
  // Streamlined ice-white shell. Receding fins and the two radio cups
  // silhouette the helmet even when Windows draws it at 16 pixels.
  for (const x of [0,1]) {
    const reflect=(col)=>x?31-col:col;
    for(let row=0;row<8;row++) {
      for(let col=0;col<Math.min(8,2+row);col++) {
        const color=col===0||col===row+1||row===7?'k':col<3?(x?'r':'t'):col===3?'w':'d';
        paint(reflect(col+2+Math.floor(row/2)),row+5,color);
      }
    }
  }
  const outline=[[12,19],[10,21],[8,23],[7,24],[6,25],[5,26],[5,26],[4,27],
    [4,27],[3,28],[3,28],[3,28],[3,28],[3,28],[3,28],[3,28],[3,28],[4,27],
    [4,27],[5,26],[5,26],[6,25],[7,24],[8,23],[9,22],[11,20],[12,19]];
  outline.forEach(([x,end],i)=>{
    const y=2+i;
    span(y,x,end,"k");
    if (i===0||i===outline.length-1) return;
    span(y,x+1,end-1,"v"); span(y,x+1,end-3,"b");span(y,x+1,end-5,"l");
    if(y<24) span(y,x+1,end-8,"a");
    if(y<10) span(y,x+2,end-10,"w");
    paint(x+1,y,"t"); paint(end-1,y,"m");
  });
  line(10,3, "kkcccccccpmk");line(9,4,"kcwwwwwawwpmlk");
  line(10,7,"  aaaaaaa  ");line(10,8,"aallllllllla");
  for (let y=10;y<=21;y++){
    const edge=y===10||y===21?8:y===11||y===20?6:5;
    span(y,edge,31-edge,"k");
    if(y>10&&y<21){
      span(y,edge+1,30-edge, y<=13?"d":y<17?"n":"k");
      paint(edge,y,"e");paint(31-edge,y,"j");
    }
  }
  line(9,9,"llbbbbbbbbbbll");
  line(7,10,"ekkddddddddddddkkj");
  line(6,11,"etbbbbbb    vvvvvvrj");
  line(6,12,"cwwt            pmmr");
  line(6,13,"tw                mr");
  line(5,19,"ebtnn            ndvrj");
  line(6,20,"ektte           mmrk");
  line(8,21,"ebk          krv");
  line(8,22,"wctlkkkkkkkkpmmd");
  line(9,23,"walllbbbbblldv");
  line(10,24,"cnaakkakkkav");
  line(11,25,"lbnkkkkkvv");
  line(12,26,"blnaaalv");
  line(12,27,"kebllbvk");
  // A floating cyclops eye with a sunset iris and a pair of catchlights.
  const iris=[
    "   kkkkkk   ",
    "  kiiyyyyk  ",
    " kiyyooyyyk ",
    "kiywwkkkoook",
    "kiywwkkkkoak",
    "kyokkkkkkoik",
    "komkkkkwkmok",
    "krmmkkkkmmrk",
    " krmpppmmrk ",
    "  kjrrrrjk  ",
    "   kkkkkk   "
  ];
  iris.forEach((row,i)=>line(10,10+i,row));
  if(face===1) {
    for(let y=11;y<21;y++)span(y,10,21,"k");
    ["   mmmmm  ","  myyyyym "," myyiiiyym","myyikkkiyy","yyikkkkkyy","ikkkkkkkki"].forEach((s,i)=>line(11,13+i,s));
    line(7,18,"rrm            mrr"); line(12,24,"kkkkkkkk");line(13,25,"krrmrk");
  } else if(face===2) {
    for(let y=11;y<20;y++)span(y,10,21,"k");
    ["   etttte   ","  tcwwwctt  "," tcwwtttctt ","ecwwtkkkttte","tcttkkkkkttt",
     "etttkkkkctte"," etcttttcte ","  ettcctte  ","   eettee   "].forEach((s,i)=>line(10,11+i,s));
    line(6,15,"cttttttttttttttttttc"); line(13,24,"kkkkkk");line(14,25,"bllb");
  } else if(face===3) {
    for(let y=11;y<20;y++)span(y,10,21,"k");
    ["    mmmm    ","   mwpppm   ","  mwrrrrrm  "," mrriiiirrm "," mrriiiirrm ",
     " mrriiiirrm ","  mrrrrrrm  ","   mriirm   ","    mmmm    "].forEach((s,i)=>line(10,11+i,s));
    line(12,24,"bbkkkkbb");line(13,25,"kkllkk");
  }
  for(let i=0;i<2;i++){
    const x=i?25:1;
    const phone=["  kkk "," kctbk","kctebk","ktnnbk","ktwwbk","ktctbk","ktnnbk","kebbbk"," kbbk ","  kk  "];
    phone.forEach((row,j)=>line(x,11+j,i?[...row].reverse().join("").replaceAll("t","m").replaceAll("b","v").replaceAll("e","j").replaceAll("c","p"):row));
  }
  line(3,22,"tt ");line(27,21,"mr");line(2,23,"t");line(28,22,"r");
  line(6,1,"  w");line(6,2," tcwt");line(6,3,"  c");
  line(24,25,"   p");line(24,26,"  pwm");line(24,27,"   m");
  return art;
}
const frames = [0,1,2,3].map(sprite);
const rgba = a => Buffer.concat(a.flat().map(c=>colors[c]));
write("crates/larp-gpu/src/overlay/visor/mascot.rgba",Buffer.concat(frames.map(rgba)));
function u32(n) { const b=Buffer.alloc(4);b.writeUInt32BE(n);return b; }
function chunk(tag,data) {
  const raw=Buffer.concat([Buffer.from(tag),data]);
  return Buffer.concat([u32(data.length),raw,u32(crc32(raw))]);
}
function png(width,height,pixel) {
  const rows=Buffer.alloc(height*(width*4+1));
  for(let y=0;y<height;y++) for(let x=0;x<width;x++)
    colors[pixel(x,y)].copy(rows, y*(width*4+1)+1+x*4);
  return Buffer.concat([Buffer.from("89504e470d0a1a0a","hex"),
    chunk("IHDR",Buffer.concat([u32(width),u32(height),Buffer.from([8,6,0,0,0])])),
    chunk("IDAT",deflateSync(rows,{level:9})),chunk("IEND",Buffer.alloc(0))]);
}
const icon = (n,face)=>png(n,n,(x,y)=>frames[face][Math.floor((y+.5)*32/n)][Math.floor((x+.5)*32/n)]);
function ico(face) {
  const sizes=[16,20,24,32,40,48,64,96,128,256];
  const dir=Buffer.alloc(6+16*sizes.length),parts=[dir];
  dir[2]=1;dir[4]=sizes.length;
  let offset=dir.length;
  sizes.forEach((n,i)=>{
    const at=6+i*16,frame=icon(n,face);
    dir[at]=n%256;dir[at+1]=n%256;dir[at+4]=1;dir[at+6]=32;
    dir.writeUInt32LE(frame.length,at+8);dir.writeUInt32LE(offset,at+12);
    offset+=frame.length;parts.push(frame);
  });
  return Buffer.concat(parts);
}
write("launcher/desktop/ViceVisor-Sunset.ico",ico(0));
write("launcher/desktop/ViceVisor-Mods.ico",ico(1));
write("docs/vice-visor-icon.png",icon(512,0));
const pixels=[];
for(const [key,color] of Object.entries(palette)) {
  if(key===".")continue;
  let d="";
  frames[0].forEach((row,y)=>row.forEach((v,x)=>{if(v===key)d+="M"+x+" "+y+"h1v1h-1z"}));
  pixels.push('<path fill="#'+color+'" d="'+d+'"/>');
}
write("docs/vice-visor-helmet.svg",'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" shape-rendering="crispEdges" width="256" height="256" role="img" aria-label="Vice Visor arcade mascot">'+pixels.join("")+"</svg>\n");
write("docs/art/visor-expressions.png",png(1024,256,(x,y)=>frames[Math.floor(x/256)][y>>3][(x%256)>>3]));
