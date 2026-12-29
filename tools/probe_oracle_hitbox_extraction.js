global.window={};require('/tmp/gdsimtpdbg.js');
const out={};
for(let id=1;id<=4539;id++){
 const sim=window.GDSIM.create();
 sim.load([{id,x:100,y:15,mv:true}]);
 sim.start({x:0,y:15});
 const os=sim.debugMem.objects();
 if(!os.length)continue;
 const M=sim.debugMem.M;
 const o=os[0].ptr;
 const type=Number(M.rd32(o+0x3a0));
 const bw=M.rdf32(o+0x2fc),bh=M.rdf32(o+0x300);
 const mx=M.rdf32(o+0x394),my=M.rdf32(o+0x398);
 // only record colliding types or non-default hitboxes; skip nonexistent objects (type7 mult1 base30 is default)
 const isDefault=type===7&&mx===1&&my===1;
 if(!isDefault||type!==7)out[id]=[type,mx,my,bw,bh];
}
require('fs').writeFileSync('/tmp/oracle_hitboxes.json',JSON.stringify(out));
console.log('extracted',Object.keys(out).length);
