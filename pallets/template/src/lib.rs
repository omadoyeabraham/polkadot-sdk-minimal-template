//! A shell pallet built with [`frame`].

#![cfg_attr(not(feature = "std"), no_std)]

use frame::prelude::*;

// Re-export all pallet parts, this is needed to properly import the pallet into the runtime.
pub use pallet::*;

#[frame::pallet(dev_mode)]
pub mod pallet {
    use super::*;

    /// The balance type for a user's account
    pub type Balance = u128;

    #[pallet::config]
    pub trait Config: frame_system::Config {}

    /// The total amount of the cryptocurrency that has been minted
    #[pallet::storage]
    pub type TotalIssuance<T: Config> = StorageValue<Value = Balance>;

    /// The storage mapping for all accounts and their balances
    #[pallet::storage]
    pub type Balances<T: Config> = StorageMap<Key = T::AccountId, Value = Balance>;

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    /// Dispatchable functions in the pallet
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Mint new tokens in an unsafe manner (Not recommended for production)
        pub fn mint_unsafe(
            origin: T::RuntimeOrigin,
            destination: T::AccountId,
            amount: Balance,
        ) -> DispatchResult {
            // Ensure that the caller to this fn is signed
            let _minter = ensure_signed(origin)?;

            // Increment the balance of the intended account by the amount to be minted
            Balances::<T>::mutate(destination, |dest_balance| {
                *dest_balance = Some(dest_balance.unwrap_or(0) + amount)
            });

            // Update the total issuance with the newly minted tokens
            TotalIssuance::<T>::mutate(|total| *total = Some(total.unwrap_or(0) + amount));

            Ok(())
        }

        /// Transfer `amount` from `origin` to `dest`
        pub fn transfer(
            origin: T::RuntimeOrigin,
            dest: T::AccountId,
            amount: Balance,
        ) -> DispatchResult {
            let sender = ensure_signed(origin)?;
            let sender_balance =
                Balances::<T>::get(&sender).ok_or("Sender's account does not exist")?;
            let reminder = sender_balance
                .checked_sub(amount)
                .ok_or("Insufficient balance for transfer")?;

            // Debit the sender and credit the receiver
            Balances::<T>::mutate(&dest, |receiver_balance| {
                *receiver_balance = Some(receiver_balance.unwrap_or(0) + amount)
            });
            Balances::<T>::insert(&sender, reminder);

            Ok(())
        }
    }
}

#[cfg(test)]
mod test {
    use super::pallet as pallet_currency;
    use frame::testing_prelude::*;

    construct_runtime! {
        pub enum Runtime {
            System: frame_system,
            Currency: pallet_currency,
        }
    }

    #[derive_impl(frame_system::pallet::config_preludes::TestDefaultConfig)]
    impl frame_system::Config for Runtime {
        type Block = MockBlock<Runtime>;
        type AccountId = u64;
    }

    impl pallet_currency::Config for Runtime {}

    // #[test]
    // fn first_test() {
    //     TestState::new_empty().execute_with(|| {
    //         // We expect Alice's account to have no funds.
    //         assert_eq!(Balances::<Runtime>::get(&ALICE), None);
    //         assert_eq!(TotalIssuance::<Runtime>::get(), None);
    //
    //         // mint some funds into Alice's account.
    //         assert_ok!(Pallet::<Runtime>::mint_unsafe(
    //             RuntimeOrigin::signed(ALICE),
    //             ALICE,
    //             100
    //         ));
    //
    //         // re-check the above
    //         assert_eq!(Balances::<Runtime>::get(&ALICE), Some(100));
    //         assert_eq!(TotalIssuance::<Runtime>::get(), Some(100));
    //     })
    // }

    #[test]
    fn mint_unsafe_works() {
        TestState::new_empty().execute_with(|| {
            //given
            assert_eq!(pallet_currency::Balances::<Runtime>::get(&42u64), None);

            // when
            assert_ok!(pallet_currency::Pallet::<Runtime>::mint_unsafe(
                RuntimeOrigin::signed(1),
                42u64,
                50
            ));

            // then
            assert_eq!(pallet_currency::Balances::<Runtime>::get(&42u64), Some(50));
        });
    }

    #[test]
    fn transfer_works() {
        todo!();
    }

    #[test]
    fn transfer_fails_on_nonexistent_sender() {
        todo!();
    }

    #[test]
    fn transfer_fails_when_on_insufficient_balance() {
        todo!();
    }
}
