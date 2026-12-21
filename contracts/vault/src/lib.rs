#![no_std]
use soroban_sdk::{contract, contracterror, contractevent, contractimpl, contracttype, panic_with_error, token, Address, BytesN, Env};

const KEEP: u32 = 250_000;
const LOW: u32 = 50_000;
const MAX_APPROVAL_SECONDS: u64 = 30 * 24 * 60 * 60;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum VaultError {
    InvalidAmount = 1, InvalidExpiry = 2, InsufficientBalance = 3,
    MissingApproval = 4, StalePolicy = 5, Expired = 6,
    AmountMismatch = 7, PolicyViolation = 8, Overflow = 9,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Policy {
    pub owner: Address, pub router: Address, pub token: Address,
    pub vendor: Address, pub category: u32, pub cap: i128, pub epoch: u32,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Approval { pub amount: i128, pub expiry: u64, pub epoch: u32 }
#[contracttype]
enum Key { Policy, Approval(BytesN<32>) }

#[contractevent]
pub struct CommitmentApproved {
    #[topic] pub digest: BytesN<32>,
    pub owner: Address, pub amount: i128, pub expiry: u64, pub epoch: u32,
}
#[contractevent]
pub struct CommitmentRevoked { #[topic] pub digest: BytesN<32>, pub owner: Address }
#[contractevent]
pub struct ContributionPaid { #[topic] pub digest: BytesN<32>, pub vendor: Address, pub amount: i128 }
#[contractevent]
pub struct PolicyChanged { pub owner: Address, pub vendor: Address, pub category: u32, pub cap: i128, pub epoch: u32 }
#[contractevent]
pub struct OwnerWithdrawal { pub owner: Address, pub amount: i128 }

fn check(e: &Env, ok: bool, err: VaultError) { if !ok { panic_with_error!(e,err) } }
fn bounds(e: &Env)->(u32,u32) { let target=KEEP.min(e.storage().max_ttl()); (LOW.min(target),target) }
fn keep_instance(e: &Env) { let (low,target)=bounds(e); e.storage().instance().extend_ttl(low,target); }
fn keep_key(e: &Env, key: &Key) { let (low,target)=bounds(e); e.storage().persistent().extend_ttl(key,low,target); }
fn policy(e: &Env) -> Policy { e.storage().instance().get(&Key::Policy).unwrap() }

#[contract]
pub struct Vault;
#[contractimpl]
impl Vault {
    pub fn __constructor(e: Env, owner: Address, router: Address, token: Address, vendor: Address, category: u32, cap: i128) {
        check(&e,cap>0,VaultError::InvalidAmount);
        e.storage().instance().set(&Key::Policy,&Policy {owner,router,token,vendor,category,cap,epoch:0});
        keep_instance(&e);
    }
    pub fn configuration(e: Env)->Policy { policy(&e) }
    pub fn balance(e: Env)->i128 { token::Client::new(&e,&policy(&e).token).balance(&e.current_contract_address()) }
    pub fn approval(e: Env,digest: BytesN<32>)->Option<Approval> { e.storage().persistent().get(&Key::Approval(digest)) }

    // A revocable commitment, not a reservation: balance is checked again at settlement.
    pub fn approve(e: Env,digest: BytesN<32>,amount:i128,expiry:u64) {
        let p=policy(&e); p.owner.require_auth();
        let now=e.ledger().timestamp();
        check(&e,amount>0 && amount<=p.cap,VaultError::InvalidAmount);
        check(&e,expiry>now && expiry-now<=MAX_APPROVAL_SECONDS,VaultError::InvalidExpiry);
        check(&e,Self::balance(e.clone())>=amount,VaultError::InsufficientBalance);
        let key=Key::Approval(digest.clone());
        e.storage().persistent().set(&key,&Approval{amount,expiry,epoch:p.epoch});
        keep_instance(&e); keep_key(&e,&key);
        CommitmentApproved{digest,owner:p.owner,amount,expiry,epoch:p.epoch}.publish(&e);
    }
    pub fn revoke(e: Env,digest:BytesN<32>) {
        let p=policy(&e); p.owner.require_auth();
        e.storage().persistent().remove(&Key::Approval(digest.clone()));
        keep_instance(&e); CommitmentRevoked{digest,owner:p.owner}.publish(&e);
    }
    pub fn set_policy(e:Env,vendor:Address,category:u32,cap:i128) {
        let mut p=policy(&e); p.owner.require_auth(); check(&e,cap>0,VaultError::InvalidAmount);
        p.vendor=vendor; p.category=category; p.cap=cap;
        p.epoch=p.epoch.checked_add(1).unwrap_or_else(||panic_with_error!(&e,VaultError::Overflow));
        e.storage().instance().set(&Key::Policy,&p); keep_instance(&e);
        PolicyChanged{owner:p.owner,vendor:p.vendor,category:p.category,cap:p.cap,epoch:p.epoch}.publish(&e);
    }
    // No platform administrator can withdraw. Owner can recover uncommitted or committed funds;
    // revocable commitments deliberately do not guarantee that funds remain available.
    pub fn withdraw(e:Env,amount:i128) {
        let p=policy(&e); p.owner.require_auth();
        check(&e,amount>0,VaultError::InvalidAmount);
        check(&e,Self::balance(e.clone())>=amount,VaultError::InsufficientBalance);
        token::Client::new(&e,&p.token).transfer(&e.current_contract_address(),&p.owner,&amount);
        keep_instance(&e); OwnerWithdrawal{owner:p.owner,amount}.publish(&e);
    }
    // Only the immutable factory router can invoke a payable allocation.
    pub fn pay(e:Env,digest:BytesN<32>,vendor:Address,category:u32,amount:i128) {
        let p=policy(&e); p.router.require_auth();
        let key=Key::Approval(digest.clone());
        let a:Approval=e.storage().persistent().get(&key).unwrap_or_else(||panic_with_error!(&e,VaultError::MissingApproval));
        check(&e,a.epoch==p.epoch,VaultError::StalePolicy);
        check(&e,e.ledger().timestamp()<a.expiry,VaultError::Expired);
        check(&e,a.amount==amount,VaultError::AmountMismatch);
        check(&e,amount>0 && amount<=p.cap && p.vendor==vendor && p.category==category,VaultError::PolicyViolation);
        check(&e,Self::balance(e.clone())>=amount,VaultError::InsufficientBalance);
        e.storage().persistent().remove(&key);
        token::Client::new(&e,&p.token).transfer(&e.current_contract_address(),&vendor,&amount);
        keep_instance(&e); ContributionPaid{digest,vendor,amount}.publish(&e);
    }
    pub fn maintain(e:Env,digest:BytesN<32>) {
        keep_instance(&e); let key=Key::Approval(digest);
        if e.storage().persistent().has(&key) {keep_key(&e,&key);}
    }
}
