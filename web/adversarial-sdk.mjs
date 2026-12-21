import assert from 'node:assert/strict';
import fs from 'node:fs';import path from 'node:path';import {execFileSync} from 'node:child_process';
import {ROUTER,ASSET,network,DEMO_VENDOR,VIEW_SOURCE,addr,b32,u32,u64,i128,hex,amount,read,readVault,readInvoice,invoiceValue,write,rpcServer,stateName} from './chain.mjs';
const base=path.join(process.env.USERPROFILE,'stellar-viability-dec20'),cli=path.join(base,'stellar.exe'),cfg=path.join(base,'config');
const evidence=path.join(process.env.USERPROFILE,'allocra-testnet-demo','adversarial-sdk.json');
if(fs.existsSync(evidence))throw Error('Checkpoint exists. Inspect confirmed and pending transactions before any restart.');
const permanent='GC4ZGLOS44GEN2KS3XMBOP7DMK6VYNKUPBWGXGF53ETQK4D37YSNUVW7';
const aliases=['lab-a','lab-b','lab-c','lab-vendor'];const owners=aliases.map(a=>execFileSync(cli,['--config-dir',cfg,'keys','address',a],{encoding:'utf8'}).trim());assert.equal(new Set(owners).size,4);assert(!owners.includes(permanent));assert.equal(owners[0],VIEW_SOURCE);assert.equal(owners[3],DEMO_VENDOR);
const [A,B,C,V]=owners;const nonce=2026122102n,reference='d4'+'22'.repeat(31),doc='cd'.repeat(32);
const report={router:ROUTER,asset:ASSET,nonce:String(nonce),reference,actors:owners,steps:[],passed:false};const save=()=>fs.writeFileSync(evidence,JSON.stringify(report,(_,v)=>typeof v==='bigint'?String(v):v,2));save();
function adapter(n){return {getNetworkDetails:async()=>({networkPassphrase:network}),getAddress:async()=>({address:owners[n]}),signTransaction:async(xdr)=>{const signed=execFileSync(cli,['--config-dir',cfg,'--quiet','tx','sign','--network','testnet','--sign-with-key',aliases[n],'--auto-sign',xdr],{encoding:'utf8',timeout:30000}).trim();if(!/^[A-Za-z0-9+/=]+$/.test(signed))throw Error('Unexpected signing response');return{signedTxXdr:signed,signerAddress:owners[n]};}};}
async function step(label,n,id,fn,args){let e={label,actor:owners[n],function:fn};report.steps.push(e);save();const r=await write(id,fn,args,owners[n],adapter(n),(msg,err,hash)=>{console.log(label,msg,hash||'');if(hash){e.hash=hash;save();}});e.hash=r.hash;e.status='confirmed';e.ledger=r.receipt.ledger;save();return r;}
const vaults=[];for(let i=0;i<2;i++){assert.equal(await read(ROUTER,'get_vault',[addr(owners[i]),u64(nonce)]),null);await step('create '+i,i,ROUTER,'create_vault',[addr(owners[i]),u64(nonce),addr(V),u32(1),i128(amount('2'))]);const v=await read(ROUTER,'get_vault',[addr(owners[i]),u64(nonce)]);assert(v);vaults.push(v);report.vaults=vaults;save();await step('fund '+i,i,ASSET,'transfer',[addr(owners[i]),addr(v),i128(amount('2'))]);}
const balance=()=>Promise.all([...vaults,V].map(v=>read(ASSET,'balance',[addr(v)])));
assert.equal(await readInvoice(V,reference),null);
const invoice=invoiceValue({vendor:V,reference,doc,category:1,version:1,allocations:[{vault:vaults[0],amount:'0.4'},{vault:vaults[1],amount:'0.6'}]});
await step('publish',3,ROUTER,'publish',[invoice]);const record=await readInvoice(V,reference);const digest=hex(record.commitment);report.digest=digest;save();
const exp=BigInt(Math.floor(Date.now()/1000)+3600);const APPROVE=(i,n,label)=>step(label,i,vaults[i],'approve',[b32(digest),i128(amount(n)),u64(exp)]);
const settleArgs=[addr(V),b32(reference)];async function reject(label,code){const before=await balance();let error='';try{await read(ROUTER,'settle',settleArgs);}catch(e){error=e.message;}assert(error.includes('Contract, #'+code),label+': '+error);assert.deepEqual(await balance(),before);assert.equal(stateName((await readInvoice(V,reference)).status),'Open');report.steps.push({label,status:'simulation rejected',errorCode:code,balancesUnchanged:true});save();console.log('PASS',label,'error',code);}
await APPROVE(0,'0.3','wrong amount A');await APPROVE(1,'0.6','approve B');await reject('wrong amount rejected',7);
await step('revoke A',0,vaults[0],'revoke',[b32(digest)]);await reject('revoked approval rejected',4);
await APPROVE(0,'0.4','exact approval A');await step('change B policy epoch',1,vaults[1],'set_policy',[addr(V),u32(1),i128(amount('2'))]);await reject('stale approval rejected',5);
await APPROVE(1,'0.6','renew B');
let signCalled=false;const wrongWallet={...adapter(2),signTransaction:async()=>{signCalled=true;throw Error('Unexpected signature request');}};await assert.rejects(()=>write(vaults[0],'withdraw',[i128(amount('0.1'))],C,wrongWallet,()=>{}),/Another account authorization|simulation failed|transaction simulation|auth/i);assert.equal(signCalled,false);report.steps.push({label:'unauthorized withdrawal blocked before signer',status:'rejected'});save();
await assert.rejects(()=>write(ROUTER,'settle',settleArgs,C,{...adapter(2),getNetworkDetails:async()=>({networkPassphrase:'not testnet'})},()=>{}),/Switch your wallet/);await assert.rejects(()=>write(ROUTER,'settle',settleArgs,C,{...adapter(2),getAddress:async()=>({address:A})},()=>{}),/account changed/);
report.before=await balance();await step('third-party relay settlement',2,ROUTER,'settle',settleArgs);report.after=await balance();assert.deepEqual(report.after.map((n,i)=>n-report.before[i]),[-4000000n,-6000000n,10000000n]);assert.equal(stateName((await readInvoice(V,reference)).status),'Settled');
report.steps.push({label:'network and account mismatch blocked',status:'rejected'});report.passed=true;save();console.log('PASS adversarial SDK signed testnet run; original demo untouched');
