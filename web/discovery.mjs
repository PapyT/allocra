import {scValToNative} from '@stellar/stellar-sdk';
import {ROUTER,DEMO_VENDOR,DEMO_REFERENCE,rpcServer,hex,isAccount,isVault,readInvoice,readVault,stateName} from './chain.mjs';
export const DEPLOY_LEDGER=6353793;
const key=(vendor,reference)=>vendor+':'+reference;
const seedVaults=[
  ['CBHR4OF6NLZJA2W6RFKWXHYFGHGE4IO4ZC6GQD6UBPKKZFC4SG6N4QPX','GDGW6C3ZCWU6YZ4ZGLQ7U5OSFWV4MQB4Z3BJK6LA2RNFMTDKQJWRRXM6'],
  ['CBJOQI5PZPAYW5PJ5NUFWQSAT6NMCGVJNHNEIGJRZBNCC4ARYN6KUQ6V','GDHIQG67EVSP3EFCKYFTMGECAXMAYSM43DKACASI3XQAWFZT4POR7H6K'],
  ['CAS6T7QQHHBXLMLHOGBN63IM7HEW3SNUOCP6H6FG5KZXACZCMQAR3I54','GCASR2PKNBSO53R5D2KZSNLESO6G7JG4JDXKB2ETXJHFN7ZWCU5DQJPK']
];
const STORE='allocra:directory:testnet:'+ROUTER;
const VALID_REFERENCE=/^[a-f0-9]{64}$/;
function vaultIdentity(x){return x&&isVault(x.vault)&&isAccount(x.owner);}
function invoiceIdentity(x){return x&&isAccount(x.vendor)&&typeof x.reference==='string'&&VALID_REFERENCE.test(x.reference);}
export function mergeDirectory(...indexes){
  const vaults=new Map(),invoices=new Map();
  for(const index of indexes){for(const v of index?.vaults||[])if(vaultIdentity(v))vaults.set(v.vault,{vault:v.vault,owner:v.owner,ledger:Math.max(Number(v.ledger)||0,vaults.get(v.vault)?.ledger||0)});for(const i of index?.invoices||[])if(invoiceIdentity(i))invoices.set(key(i.vendor,i.reference),{vendor:i.vendor,reference:i.reference,ledger:Math.max(Number(i.ledger)||0,invoices.get(key(i.vendor,i.reference))?.ledger||0)});}
  return {vaults:[...vaults.values()].sort((a,b)=>b.ledger-a.ledger),invoices:[...invoices.values()].sort((a,b)=>b.ledger-a.ledger)};
}
export const seed=mergeDirectory({vaults:seedVaults.map(([vault,owner])=>({vault,owner,ledger:6357210})),invoices:[{vendor:DEMO_VENDOR,reference:DEMO_REFERENCE,ledger:6362143}]});
export function cachedDirectory(storage){try{return mergeDirectory(seed,JSON.parse(storage.getItem(STORE)||'{}'));}catch{return seed;}}
export function saveDirectory(storage,index){try{storage.setItem(STORE,JSON.stringify(mergeDirectory(index)));}catch{/* storage disabled: chain lookup still works */}}
export function parseEvents(events){const vaults=[],invoices=[];for(const e of events){if(String(e.contractId)!==ROUTER||!e.topic?.length)continue;try{const [kind,actor,ref]=e.topic.map(scValToNative);const value=scValToNative(e.value);if(kind==='vault_created')vaults.push({vault:value.vault,owner:actor,ledger:e.ledger});if(['invoice_published','invoice_settled','invoice_cancelled'].includes(kind)&&ref instanceof Uint8Array)invoices.push({vendor:actor,reference:hex(ref),ledger:e.ledger});}catch{/* malformed event cannot become an approved record */}}return mergeDirectory({vaults,invoices});}
export async function scanDirectory({server=rpcServer,cache=seed,limit=100,maxPages=20}={}){
  const health=await server.getHealth();const start=Math.max(DEPLOY_LEDGER,Number(health.oldestLedger));const latest=Number(health.latestLedger);if(!Number.isInteger(start)||!Number.isInteger(latest)||start>latest)throw Error('RPC ledger range unavailable.');
  let directory=mergeDirectory(seed,cache),cursor,partial=false,scanned=0;
  for(let page=0;page<maxPages;page++){const result=await server.getEvents({...(cursor?{cursor}:{startLedger:start}),filters:[{type:'contract',contractIds:[ROUTER]}],limit});if(!Array.isArray(result.events))throw Error('Invalid event response.');directory=mergeDirectory(directory,parseEvents(result.events));scanned+=result.events.length;if(result.events.length<limit)break;if(!result.cursor||cursor===result.cursor){partial=true;break;}cursor=result.cursor;if(page===maxPages-1)partial=true;}
  return {...directory,coverage:{start,latest,partial,olderEventsUnavailable:start>DEPLOY_LEDGER,scanned}};
}
export function invoiceShareUrl(base,vendor,reference){if(!invoiceIdentity({vendor,reference}))throw Error('Invalid invoice reference.');const u=new URL(base);u.hash='settle?'+new URLSearchParams({vendor,reference}).toString();return u.href;}
export function parseShare(hash){const [tab,query]=String(hash).replace(/^#/,'').split('?');if(tab!=='settle'||!query)return null;const p=new URLSearchParams(query),vendor=p.get('vendor'),reference=p.get('reference');return invoiceIdentity({vendor,reference})?{vendor,reference}:null;}
export async function inspectDirectory(index,{vaultReader=readVault,invoiceReader=readInvoice,concurrency=4}={}){
  const work=[...index.vaults.map(x=>({kind:'vault',x})),...index.invoices.map(x=>({kind:'invoice',x}))];const results=new Array(work.length);let next=0;
  await Promise.all(Array.from({length:Math.min(concurrency,work.length)},async()=>{while(next<work.length){const n=next++,{kind,x}=work[n];try{if(kind==='vault'){const {policy,balance}=await vaultReader(x.vault);if(policy.owner!==x.owner)throw Error('Owner mismatch');results[n]={kind,...x,policy,balance};}else{const r=await invoiceReader(x.vendor,x.reference);if(!r||r.invoice.vendor!==x.vendor||hex(r.invoice.reference)!==x.reference)throw Error('Record unavailable or mismatched');results[n]={kind,...x,record:r,status:stateName(r.status)};}}catch(e){results[n]={kind,...x,error:e.message||String(e)};}}}));
  return {vaults:results.filter(x=>x.kind==='vault'),invoices:results.filter(x=>x.kind==='invoice')};
}
export function relevantRecords(records,account){if(!isAccount(account))return {vaults:[],invoices:[]};const owned=new Set(records.vaults.filter(v=>!v.error&&v.owner===account).map(v=>v.vault));return {vaults:records.vaults.filter(v=>v.owner===account),invoices:records.invoices.filter(i=>i.vendor===account||i.record?.invoice.allocations.some(a=>owned.has(a.vault)))};}
