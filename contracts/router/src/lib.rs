#![no_std]
use soroban_sdk::{contract,contractclient,contracterror,contractevent,contractimpl,contracttype,panic_with_error,token,xdr::ToXdr,Address,BytesN,Env,Vec};
const KEEP:u32=250_000;
const LOW:u32=50_000;
const MAX_VAULTS:u32=5;

#[contracterror]
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
#[repr(u32)]
pub enum RouterError {
    UnknownInvoice=1, ClosedInvoice=2, WrongVersion=3, InvalidAllocation=4,
    UnknownVault=5, DuplicateVault=6, WrongTotal=7, Overflow=8,
    WrongBalanceDelta=9, ExistingVault=10, InvalidCap=11,
}
#[contractclient(name="VaultClient")]
pub trait Vault { fn pay(e:Env,digest:BytesN<32>,vendor:Address,category:u32,amount:i128); }

#[contracttype]
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct Allocation {pub vault:Address,pub amount:i128}
#[contracttype]
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct Invoice {
    pub vendor:Address, pub reference:BytesN<32>, pub version:u32, pub doc:BytesN<32>,
    pub category:u32, pub total:i128, pub allocations:Vec<Allocation>,
}
#[contracttype]
#[derive(Clone,Debug,Eq,PartialEq)]
pub enum Status {Open,Settled,Cancelled}
#[contracttype]
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct Record {
    pub invoice:Invoice,pub commitment:BytesN<32>,pub status:Status,
    pub settled_at:Option<u64>,pub settled_ledger:Option<u32>,
}
#[contracttype]
#[derive(Clone)]
struct Config {asset:Address,vault_wasm:BytesN<32>}
#[contracttype]
enum Key {Config, Vault(Address), VaultNonce(Address,u64), Obligation(Address,BytesN<32>)}

#[contractevent]
pub struct VaultCreated {#[topic] pub owner:Address,pub vault:Address,pub asset:Address,pub nonce:u64}
#[contractevent]
pub struct InvoicePublished {#[topic] pub vendor:Address,#[topic] pub reference:BytesN<32>,pub commitment:BytesN<32>,pub version:u32,pub total:i128}
#[contractevent]
pub struct InvoiceCancelled {#[topic] pub vendor:Address,#[topic] pub reference:BytesN<32>,pub commitment:BytesN<32>}
#[contractevent]
pub struct InvoiceSettled {#[topic] pub vendor:Address,#[topic] pub reference:BytesN<32>,pub commitment:BytesN<32>,pub version:u32,pub asset:Address,pub total:i128,pub allocations:Vec<Allocation>,pub ledger:u32}

fn check(e:&Env,ok:bool,err:RouterError){if !ok {panic_with_error!(e,err)}}
fn bounds(e:&Env)->(u32,u32){let target=KEEP.min(e.storage().max_ttl());(LOW.min(target),target)}
fn keep_instance(e:&Env){let (low,target)=bounds(e);e.storage().instance().extend_ttl(low,target);}
fn keep_key(e:&Env,k:&Key){let (low,target)=bounds(e);e.storage().persistent().extend_ttl(k,low,target);}
fn config(e:&Env)->Config{e.storage().instance().get(&Key::Config).unwrap()}
fn key(vendor:Address,reference:BytesN<32>)->Key{Key::Obligation(vendor,reference)}
fn record(e:&Env,k:&Key)->Record{e.storage().persistent().get(k).unwrap_or_else(||panic_with_error!(e,RouterError::UnknownInvoice))}
fn digest(e:&Env,i:&Invoice)->BytesN<32>{
    e.crypto().sha256(&(e.current_contract_address(),config(e).asset,i.clone()).to_xdr(e)).to_bytes()
}

#[contract]
pub struct Router;
#[contractimpl]
impl Router {
    pub fn __constructor(e:Env,asset:Address,vault_wasm:BytesN<32>){
        e.storage().instance().set(&Key::Config,&Config{asset,vault_wasm});keep_instance(&e);
    }
    pub fn asset(e:Env)->Address{config(&e).asset}
    // Only factory-created vaults can appear in an invoice allocation.
    pub fn create_vault(e:Env,owner:Address,nonce:u64,vendor:Address,category:u32,cap:i128)->Address{
        owner.require_auth();check(&e,cap>0,RouterError::InvalidCap);
        let nk=Key::VaultNonce(owner.clone(),nonce);
        check(&e,!e.storage().persistent().has(&nk),RouterError::ExistingVault);
        let c=config(&e);
        let salt=e.crypto().sha256(&(owner.clone(),nonce).to_xdr(&e)).to_bytes();
        let v=e.deployer().with_current_contract(salt).deploy_v2(c.vault_wasm,(&owner,e.current_contract_address(),&c.asset,&vendor,category,cap));
        let vk=Key::Vault(v.clone()); e.storage().persistent().set(&vk,&owner);
        e.storage().persistent().set(&nk,&v); keep_instance(&e);keep_key(&e,&vk);keep_key(&e,&nk);
        VaultCreated{owner,vault:v.clone(),asset:c.asset,nonce}.publish(&e);v
    }
    pub fn vault_owner(e:Env,vault:Address)->Option<Address>{e.storage().persistent().get(&Key::Vault(vault))}
    pub fn get_vault(e:Env,owner:Address,nonce:u64)->Option<Address>{e.storage().persistent().get(&Key::VaultNonce(owner,nonce))}
    pub fn get_record(e:Env,vendor:Address,reference:BytesN<32>)->Option<Record>{
        e.storage().persistent().get(&key(vendor,reference))
    }
    // Canonical scope is this router + vendor wallet + stable vendor invoice reference.
    pub fn publish(e:Env,i:Invoice)->BytesN<32>{
        i.vendor.require_auth();
        let k=key(i.vendor.clone(),i.reference.clone());
        if let Some(old)=e.storage().persistent().get::<_,Record>(&k){
            check(&e,old.status==Status::Open,RouterError::ClosedInvoice);
            check(&e,old.invoice.version.checked_add(1)==Some(i.version),RouterError::WrongVersion);
        }else{check(&e,i.version==1,RouterError::WrongVersion);}
        check(&e,i.total>0 && i.allocations.len()>=2 && i.allocations.len()<=MAX_VAULTS,RouterError::InvalidAllocation);
        let mut sum=0i128;
        for n in 0..i.allocations.len(){
            let a=i.allocations.get(n).unwrap();
            check(&e,a.amount>0 && a.vault!=i.vendor,RouterError::InvalidAllocation);
            let vk=Key::Vault(a.vault.clone());
            check(&e,e.storage().persistent().has(&vk),RouterError::UnknownVault);keep_key(&e,&vk);
            for j in 0..n{check(&e,i.allocations.get(j).unwrap().vault!=a.vault,RouterError::DuplicateVault);}
            sum=sum.checked_add(a.amount).unwrap_or_else(||panic_with_error!(&e,RouterError::Overflow));
        }
        check(&e,sum==i.total,RouterError::WrongTotal);
        let commitment=digest(&e,&i);
        let r=Record{invoice:i.clone(),commitment:commitment.clone(),status:Status::Open,settled_at:None,settled_ledger:None};
        e.storage().persistent().set(&k,&r);keep_key(&e,&k);keep_instance(&e);
        InvoicePublished{vendor:i.vendor,reference:i.reference,commitment:commitment.clone(),version:i.version,total:i.total}.publish(&e);
        commitment
    }
    pub fn cancel(e:Env,vendor:Address,reference:BytesN<32>){
        vendor.require_auth();let k=key(vendor.clone(),reference.clone());let mut r=record(&e,&k);
        check(&e,r.status==Status::Open,RouterError::ClosedInvoice);
        r.status=Status::Cancelled;e.storage().persistent().set(&k,&r);keep_key(&e,&k);keep_instance(&e);
        InvoiceCancelled{vendor,reference,commitment:r.commitment}.publish(&e);
    }
    // Anyone may relay a previously approved obligation. No relay receives or pools funds.
    pub fn settle(e:Env,vendor:Address,reference:BytesN<32>){
        let k=key(vendor.clone(),reference.clone());let mut r=record(&e,&k);
        check(&e,r.status==Status::Open,RouterError::ClosedInvoice);
        let i=r.invoice.clone(); let asset=config(&e).asset;
        let t=token::Client::new(&e,&asset);let before=t.balance(&vendor);
        r.status=Status::Settled;r.settled_at=Some(e.ledger().timestamp());r.settled_ledger=Some(e.ledger().sequence());
        e.storage().persistent().set(&k,&r);
        for a in i.allocations.clone(){
            let vk=Key::Vault(a.vault.clone());
            check(&e,e.storage().persistent().has(&vk),RouterError::UnknownVault);keep_key(&e,&vk);
            VaultClient::new(&e,&a.vault).pay(&r.commitment,&vendor,&i.category,&a.amount);
        }
        check(&e,t.balance(&vendor).checked_sub(before)==Some(i.total),RouterError::WrongBalanceDelta);
        keep_key(&e,&k);keep_instance(&e);
        InvoiceSettled{vendor,reference,commitment:r.commitment,version:i.version,asset,total:i.total,allocations:i.allocations,ledger:e.ledger().sequence()}.publish(&e);
    }
    pub fn maintain(e:Env,vendor:Address,reference:BytesN<32>){
        keep_instance(&e);let k=key(vendor,reference);
        if let Some(r)=e.storage().persistent().get::<_,Record>(&k){
            keep_key(&e,&k);
            for a in r.invoice.allocations{let vk=Key::Vault(a.vault);if e.storage().persistent().has(&vk){keep_key(&e,&vk);}}
        }
    }
}
