#[cfg(test)]
mod tests {
    use allocra_router::{Allocation,Invoice,RouterClient,Status};
    use allocra_vault::VaultClient;
    use soroban_sdk::{token,Address,BytesN,Env,IntoVal,Vec,testutils::{Address as _,Ledger as _,MockAuth,MockAuthInvoke}};
    const VAULT:&[u8]=include_bytes!("../../artifacts/vault.wasm");
    const ROUTER:&[u8]=include_bytes!("../../artifacts/router.wasm");
    const CAT:u32=1;
    struct Case{e:Env,asset:Address,vendor:Address,router:Address,owners:std::vec::Vec<Address>,vaults:std::vec::Vec<Address>,invoice:Invoice}
    fn create(n:usize)->Case{
        let e=Env::default();
        let asset=e.register_stellar_asset_contract_v2(Address::generate(&e)).address();
        let vendor=Address::generate(&e);
        let hash=e.deployer().upload_contract_wasm(VAULT);
        let router=e.register(ROUTER,(&asset,&hash));
        let r=RouterClient::new(&e,&router);
        let mut owners=std::vec::Vec::new();let mut vaults=std::vec::Vec::new();
        let mut allocations=Vec::new(&e);
        for k in 0..n{
            let owner=Address::generate(&e);let nonce=k as u64;
            e.mock_auths(&[MockAuth{address:&owner,invoke:&MockAuthInvoke{contract:&router,fn_name:"create_vault",args:(&owner,nonce,&vendor,CAT,1000i128).into_val(&e),sub_invokes:&[]}}]);
            let v=r.create_vault(&owner,&nonce,&vendor,&CAT,&1000);
            e.set_auths(&[]);
            assert_eq!(r.vault_owner(&v),Some(owner.clone()));
            assert_eq!(r.get_vault(&owner,&nonce),Some(v.clone()));
            let amount=if n==3{[500,300,200][k]}else{1000/n as i128};
            allocations.push_back(Allocation{vault:v.clone(),amount});
            owners.push(owner);vaults.push(v.clone());
            e.mock_all_auths();token::StellarAssetClient::new(&e,&asset).mint(&v,&1000);e.set_auths(&[]);
        }
        let invoice=Invoice{vendor:vendor.clone(),reference:BytesN::from_array(&e,&[42;32]),version:1,doc:BytesN::from_array(&e,&[1;32]),category:CAT,total:1000,allocations};
        let c=Case{e,asset,vendor,router,owners,vaults,invoice};publish(&c,&c.invoice);c
    }
    fn r(c:&Case)->RouterClient<'_>{RouterClient::new(&c.e,&c.router)}
    fn v(c:&Case,k:usize)->VaultClient<'_>{VaultClient::new(&c.e,&c.vaults[k])}
    fn publish(c:&Case,i:&Invoice)->BytesN<32>{
        let e=&c.e;
        e.mock_auths(&[MockAuth{address:&i.vendor,invoke:&MockAuthInvoke{contract:&c.router,fn_name:"publish",args:(i.clone(),).into_val(e),sub_invokes:&[]}}]);
        let d=r(c).publish(i);e.set_auths(&[]);d
    }
    fn try_publish(c:&Case,i:&Invoice)->bool{
        let e=&c.e;
        e.mock_auths(&[MockAuth{address:&i.vendor,invoke:&MockAuthInvoke{contract:&c.router,fn_name:"publish",args:(i.clone(),).into_val(e),sub_invokes:&[]}}]);
        let rejected=r(c).try_publish(i).is_err();e.set_auths(&[]);rejected
    }
    fn digest(c:&Case)->BytesN<32>{r(c).get_record(&c.vendor,&c.invoice.reference).unwrap().commitment}
    fn approve(c:&Case,k:usize,expiry:u64){
        let e=&c.e;let d=digest(c);let amount=c.invoice.allocations.get(k as u32).unwrap().amount;
        e.mock_auths(&[MockAuth{address:&c.owners[k],invoke:&MockAuthInvoke{contract:&c.vaults[k],fn_name:"approve",args:(&d,amount,expiry).into_val(e),sub_invokes:&[]}}]);
        v(c,k).approve(&d,&amount,&expiry);e.set_auths(&[]);
    }
    fn all(c:&Case){for k in 0..c.vaults.len(){approve(c,k,100)}}
    fn balances(c:&Case)->std::vec::Vec<i128>{
        let t=token::Client::new(&c.e,&c.asset);
        let mut b=c.vaults.iter().map(|v|t.balance(v)).collect::<std::vec::Vec<_>>();
        b.push(t.balance(&c.vendor));b
    }
    fn reject(c:&Case){
        let before=balances(c);let old=r(c).get_record(&c.vendor,&c.invoice.reference).unwrap();
        assert!(r(c).try_settle(&c.vendor,&c.invoice.reference).is_err());
        assert_eq!(balances(c),before);assert_eq!(r(c).get_record(&c.vendor,&c.invoice.reference).unwrap(),old);
    }
    fn settle(c:&Case){r(c).settle(&c.vendor,&c.invoice.reference);}
    #[test]fn three_vault_settlement_and_replay(){
        let c=create(3);all(&c);let d=digest(&c);settle(&c);
        println!("THREE vault settlement resources: {:?}",c.e.cost_estimate().resources());
        assert_eq!(balances(&c),vec![500,700,800,1000]);
        let record=r(&c).get_record(&c.vendor,&c.invoice.reference).unwrap();
        assert_eq!(record.status,Status::Settled);assert!(record.settled_ledger.is_some());
        for k in 0..3{assert!(v(&c,k).approval(&d).is_none())}
        reject(&c);let mut revision=c.invoice.clone();revision.version=2;
        assert!(try_publish(&c,&revision));
    }
    #[test]fn five_vault_settlement(){
        let c=create(5);all(&c);settle(&c);
        println!("FIVE vault settlement resources: {:?}",c.e.cost_estimate().resources());
        assert_eq!(balances(&c),vec![800,800,800,800,800,1000]);
    }
    #[test]fn missing_last_approval_preserves_prior_approvals(){
        let c=create(3);approve(&c,0,100);approve(&c,1,100);let d=digest(&c);reject(&c);
        assert!(v(&c,0).approval(&d).is_some());assert!(v(&c,1).approval(&d).is_some());
        approve(&c,2,100);settle(&c);assert_eq!(balances(&c),vec![500,700,800,1000]);
    }
    #[test]fn owner_recovery_then_underfunded_rollback(){
        let c=create(3);all(&c);let e=&c.e;
        e.mock_auths(&[MockAuth{address:&c.owners[2],invoke:&MockAuthInvoke{contract:&c.vaults[2],fn_name:"withdraw",args:(801i128,).into_val(e),sub_invokes:&[]}}]);
        v(&c,2).withdraw(&801);e.set_auths(&[]);
        assert_eq!(balances(&c),vec![1000,1000,199,0]);reject(&c);
        e.mock_all_auths();token::StellarAssetClient::new(e,&c.asset).mint(&c.vaults[2],&1);e.set_auths(&[]);
        settle(&c);assert_eq!(balances(&c),vec![500,700,0,1000]);
    }
    #[test]fn expired_commitment(){let c=create(3);all(&c);c.e.ledger().set_timestamp(100);reject(&c);}
    #[test]fn invoice_revision_invalidates_approvals(){
        let c=create(3);all(&c);let old=digest(&c);let mut i=c.invoice.clone();i.version=2;i.doc=BytesN::from_array(&c.e,&[2;32]);
        assert_ne!(publish(&c,&i),old);reject(&c);
        assert!(try_publish(&c,&i));all(&c);settle(&c);
    }
    #[test]fn revocation_and_policy_epoch_invalidates(){
        let c=create(3);all(&c);let e=&c.e;let d=digest(&c);
        e.mock_auths(&[MockAuth{address:&c.owners[2],invoke:&MockAuthInvoke{contract:&c.vaults[2],fn_name:"revoke",args:(&d,).into_val(e),sub_invokes:&[]}}]);
        v(&c,2).revoke(&d);e.set_auths(&[]);reject(&c);approve(&c,2,100);
        e.mock_auths(&[MockAuth{address:&c.owners[2],invoke:&MockAuthInvoke{contract:&c.vaults[2],fn_name:"set_policy",args:(&c.vendor,CAT,1000i128).into_val(e),sub_invokes:&[]}}]);
        v(&c,2).set_policy(&c.vendor,&CAT,&1000);e.set_auths(&[]);reject(&c);
    }
    #[test]fn attacker_cannot_approve_withdraw_pay_publish_or_create(){
        let c=create(3);let d=digest(&c);let mut i=c.invoice.clone();i.version=2;
        assert!(v(&c,0).try_approve(&d,&500,&100).is_err());approve(&c,0,100);
        assert!(v(&c,0).try_pay(&d,&c.vendor,&CAT,&500).is_err());
        assert!(v(&c,0).try_withdraw(&1000).is_err());
        assert!(r(&c).try_publish(&i).is_err());
        assert!(r(&c).try_create_vault(&c.owners[0],&99,&c.vendor,&CAT,&1000).is_err());
        assert!(r(&c).try_cancel(&c.vendor,&c.invoice.reference).is_err());assert_eq!(balances(&c),vec![1000,1000,1000,0]);
    }
    #[test]fn malformed_and_nonfactory_allocations_rejected(){
        let c=create(3);let mut i=c.invoice.clone();i.version=2;
        let a=i.allocations.get(0).unwrap();i.allocations.set(1,a);assert!(try_publish(&c,&i));
        let mut i=c.invoice.clone();i.version=2;
        let spoof=c.e.register(VAULT,(&c.owners[0],&c.router,&c.asset,&c.vendor,CAT,1000i128));
        i.allocations.set(1,Allocation{vault:spoof,amount:300});assert!(try_publish(&c,&i));
        let mut i=c.invoice.clone();i.version=2;i.total=999;assert!(try_publish(&c,&i));
        i.total=1000;i.allocations.set(2,Allocation{vault:c.vaults[2].clone(),amount:-200});assert!(try_publish(&c,&i));
    }
    #[test]fn cancellation_is_terminal_and_vendor_reference_is_scoped(){
        let c=create(3);all(&c);let e=&c.e;
        let mut other=c.invoice.clone();other.vendor=Address::generate(e);
        let other_digest=publish(&c,&other);assert_ne!(digest(&c),other_digest);
        assert_eq!(r(&c).get_record(&other.vendor,&other.reference).unwrap().status,Status::Open);
        // Even a legitimately published other vendor invoice is not payable from these vaults.
        assert!(r(&c).try_settle(&other.vendor,&other.reference).is_err());
        e.mock_auths(&[MockAuth{address:&c.vendor,invoke:&MockAuthInvoke{contract:&c.router,fn_name:"cancel",args:(&c.vendor,&c.invoice.reference).into_val(e),sub_invokes:&[]}}]);
        r(&c).cancel(&c.vendor,&c.invoice.reference);e.set_auths(&[]);reject(&c);
        let mut i=c.invoice.clone();i.version=2;assert!(try_publish(&c,&i));
    }
    #[test]fn factory_nonce_replay(){
        let c=create(3);let e=&c.e;let owner=&c.owners[0];
        e.mock_auths(&[MockAuth{address:owner,invoke:&MockAuthInvoke{contract:&c.router,fn_name:"create_vault",args:(owner,0u64,&c.vendor,CAT,1000i128).into_val(e),sub_invokes:&[]}}]);
        assert!(r(&c).try_create_vault(owner,&0,&c.vendor,&CAT,&1000).is_err());e.set_auths(&[]);
    }
}
