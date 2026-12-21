import {Address,Contract,Networks,TransactionBuilder,rpc,nativeToScVal,scValToNative,StrKey,BASE_FEE,xdr} from '@stellar/stellar-sdk';
export const ROUTER='CBDM2YZLBUKWVBIBT655TB2FB3ZAVN4MT6YP5MI4QAXMOC6UPYMKX6SF';
export const ASSET='CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC';
export const VIEW_SOURCE='GDGW6C3ZCWU6YZ4ZGLQ7U5OSFWV4MQB4Z3BJK6LA2RNFMTDKQJWRRXM6';
export const DEMO_VENDOR='GDHP7PW7AK2F7DNEKOPBY7IALHMHQVJHFBZC73KOQY3NOVOFCQXLBARA';
export const DEMO_REFERENCE='c3'+'21'.repeat(31);
export const DEMO_SETTLEMENT='a045f7c353e6ae3bb584f013855f9d3b7f6d1984c459347f4e79b2985a330fb9';
export const rpcServer=new rpc.Server('https://soroban-testnet.stellar.org');
export const network=Networks.TESTNET, explorer='https://stellar.expert/explorer/testnet/';
export const hex=b=>Array.from(b,x=>x.toString(16).padStart(2,'0')).join('');
export const bytes=h=>{if(!/^[a-f0-9]{64}$/i.test(h))throw Error('Expected exactly 32 bytes of hexadecimal data.');return Uint8Array.from(h.match(/../g),x=>parseInt(x,16));};
const sv=(value,type)=>nativeToScVal(value,{type});
export const addr=x=>Address.fromString(x.trim()).toScVal();
export const b32=x=>sv(bytes(x),'bytes');
export const u32=x=>{const n=Number(x);if(!Number.isInteger(n)||n<1||n>4294967295)throw Error('Invalid category or version.');return sv(n,'u32');};
export const u64=x=>{const n=BigInt(x);if(n<0n||n>18446744073709551615n)throw Error('Invalid u64.');return sv(n,'u64');};
export const amount=x=>{if(!/^\d+(\.\d{1,7})?$/.test(String(x)))throw Error('Enter a positive XLM amount with at most seven decimal places.');const [w,f='']=String(x).split('.');const n=BigInt(w)*10000000n+BigInt(f.padEnd(7,'0'));if(n<=0n||n>9223372036854775807n)throw Error('Amount is outside the supported range.');return n;};
export const xlm=n=>{n=BigInt(n);const sign=n<0n?'-':'';if(n<0n)n=-n;return sign+(n/10000000n).toString()+'.'+(n%10000000n).toString().padStart(7,'0').replace(/0+$/,'').padEnd(2,'0')+' XLM';};
export const i128=x=>sv(BigInt(x),'i128');
export const isAccount=x=>StrKey.isValidEd25519PublicKey(x);
export const isVault=x=>StrKey.isValidContract(x);
export const stateName=s=>Array.isArray(s)?String(s[0]):typeof s==='object'&&s?Object.keys(s)[0]:String(s);
export const struct=fields=>new xdr.ScValMap(Object.keys(fields).sort().map(k=>new xdr.ScMapEntry({key:sv(k,'symbol'),val:fields[k]})));
export const vec=items=>new xdr.ScValVec(items);
export function invoiceValue({vendor,reference,doc,category,version,allocations}){if(!isAccount(vendor))throw Error('Invalid vendor address.');if(allocations.length<2||allocations.length>5)throw Error('Choose 2–5 allocations.');const vs=allocations.map(a=>a.vault);if(vs.some(v=>!isVault(v))||new Set(vs).size!==vs.length)throw Error('Enter distinct valid vault addresses.');const amounts=allocations.map(a=>amount(a.amount));return struct({allocations:vec(allocations.map((a,i)=>struct({vault:addr(a.vault),amount:i128(amounts[i])}))),category:u32(category),doc:b32(doc),reference:b32(reference),total:i128(amounts.reduce((a,b)=>a+b,0n)),vendor:addr(vendor),version:u32(version)});}
export async function makeTx(id,fn,args,source){const src=await rpcServer.getAccount(source);return new TransactionBuilder(src,{fee:BASE_FEE,networkPassphrase:network}).addOperation(new Contract(id).call(fn,...args)).setTimeout(120).build();}
export async function read(id,fn,args=[]){const t=await makeTx(id,fn,args,VIEW_SOURCE);const sim=await rpcServer.simulateTransaction(t);if(rpc.Api.isSimulationError(sim))throw Error(sim.error);if(!sim.result)throw Error('No simulation result returned.');return scValToNative(sim.result.retval);}
export async function readInvoice(vendor,ref){return read(ROUTER,'get_record',[addr(vendor),b32(ref)]);}
export async function readVault(vault){if(!isVault(vault))throw Error('Enter a valid vault contract address.');const owner=await read(ROUTER,'vault_owner',[addr(vault)]);if(!owner)throw Error('This vault is not registered by the Allocra router.');const [policy,balance]=await Promise.all([read(vault,'configuration'),read(vault,'balance')]);if(policy.owner!==owner||policy.router!==ROUTER||policy.token!==ASSET)throw Error('Vault configuration does not match registry.');return {policy,balance};}
export function eligibilityReason({approval,policy,balance,allocation,invoice,now=Math.floor(Date.now()/1000)}){
  if(policy.vendor!==invoice.vendor||Number(policy.category)!==Number(invoice.category)||BigInt(policy.cap)<BigInt(allocation.amount))return 'Policy mismatch';
  if(BigInt(balance)<BigInt(allocation.amount))return 'Insufficient balance';
  if(!approval)return 'Approval missing';
  if(Number(approval.epoch)!==Number(policy.epoch))return 'Policy changed';
  if(BigInt(approval.expiry)<=BigInt(now))return 'Approval expired';
  if(BigInt(approval.amount)!==BigInt(allocation.amount))return 'Amount mismatch';
  return 'Ready';
}
export function approvalReady(args){return eligibilityReason(args)==='Ready';}
export async function ledgerTime(){const health=await rpcServer.getHealth();const t=Number(health.latestLedgerCloseTime);if(!Number.isSafeInteger(t)||t<=0)throw Error('Ledger clock unavailable. Refresh before approving.');return t;}
export async function write(id,fn,args,selected,wallet,status){if(!selected||!isAccount(selected))throw Error('Connect a Testnet wallet first.');const n=await wallet.getNetworkDetails();if(n.error||n.networkPassphrase!==network)throw Error('Switch your wallet to Testnet.');const a=await wallet.getAddress();if(a.error||a.address!==selected)throw Error('Wallet account changed. Disconnect and reconnect.');status('Simulating '+fn+' against the live contract…');const raw=await makeTx(id,fn,args,selected);const prepared=await rpcServer.prepareTransaction(raw);for(const op of prepared.operations){for(const entry of op.auth||[]){if(entry.credentials.type!=='sorobanCredentialsSourceAccount')throw Error('Another account authorization is required. Only the selected wallet may sign this action.');}}if(BigInt(prepared.fee)>50000000n)throw Error('Estimated fee exceeds the 5 test XLM safety limit.');status('Review Testnet '+fn+' · estimated maximum fee '+xlm(prepared.fee)+' · account '+selected.slice(0,7)+'…'+selected.slice(-6)+'.');const signed=await wallet.signTransaction(prepared.toXDR(),{networkPassphrase:network,address:selected});if(signed.error)throw Error(signed.error.message||String(signed.error));if(!signed.signedTxXdr||signed.signerAddress&&signed.signerAddress!==selected)throw Error('Wallet did not return the expected signature.');const submitted=TransactionBuilder.fromXDR(signed.signedTxXdr,network);if(hex(submitted.hash())!==hex(prepared.hash()))throw Error('Wallet returned a different transaction.');const response=await rpcServer.sendTransaction(submitted);if(response.status!=='PENDING'&&response.status!=='DUPLICATE')throw Error('Transaction not accepted: '+response.status);status('Submitted; waiting for ledger confirmation…',false,response.hash);for(let i=0;i<35;i++){await new Promise(r=>setTimeout(r,2000));const receipt=await rpcServer.getTransaction(response.hash);if(receipt.status==='SUCCESS'){status('Confirmed on Stellar Testnet: '+fn,false,response.hash);return {hash:response.hash,receipt};}if(receipt.status==='FAILED')throw Error('Transaction failed on ledger. Hash: '+response.hash);}throw Error('Confirmation timed out; inspect transaction before retrying: '+response.hash);}
