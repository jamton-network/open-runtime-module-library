use core::marker::PhantomData;
use frame_support::{
	pallet_prelude::*, storage_alias, traits::{OnRuntimeUpgrade, StorageVersion}, weights::Weight, Twox64Concat,
};
use sp_runtime::Vec;
use xcm::{v4, v5};

use crate::{Config, Pallet, LocationToAssetId};

const LOG_TARGET: &'static str = "migrations::asset_registry";

pub mod v2 {
	use super::*;

	#[storage_alias]
	pub type LocationToAssetId<T: Config> = StorageMap<Pallet<T>, Twox64Concat, v4::Location, <T as Config>::AssetId, OptionQuery>;
}

pub struct V3UseXCMv5Location<T> {
	_phantom: PhantomData<T>,
}

impl<T> OnRuntimeUpgrade for V3UseXCMv5Location<T>
where
	T: Config,
{
	fn on_runtime_upgrade() -> Weight {
        let storage_version = Pallet::<T>::on_chain_storage_version();
        if storage_version != StorageVersion::new(2) {
            log::info!(
                target: LOG_TARGET,
                "Skipping V3UseXCMv5Location as onchain storage version is not 2",
            );

            return T::DbWeight::get().reads_writes(1, 0);
        }

		log::info!(
			target: LOG_TARGET,
			"V3UseXCMv5Location is running...",
		);

		let mut total_weight = Weight::zero();

		let keys = v2::LocationToAssetId::<T>::iter_keys().collect::<Vec<_>>();

        for old_key in keys {
            if let Ok(key) = v5::Location::try_from(old_key.clone()) {
                if let Some(value) = v2::LocationToAssetId::<T>::take(&old_key) {
                    LocationToAssetId::<T>::insert(key.clone(), value);

                    total_weight = total_weight.saturating_add(T::DbWeight::get().reads_writes(1, 2));
    
                    log::info!(
                        target: LOG_TARGET,
                        "Migrated: {:?}",
                        key
                    );
                } else {
                    total_weight = total_weight.saturating_add(T::DbWeight::get().reads_writes(1, 0));

                    // impossible?
                    log::error!(
                        target: LOG_TARGET,
                        "No value under key from iter_keys: {:?}",
                        old_key
                    );
                    continue;
                } 
            } else {
                total_weight = total_weight.saturating_add(T::DbWeight::get().reads_writes(1, 0));

                log::error!(
                    target: LOG_TARGET,
                    "Failed to update key: {:?}",
                    old_key
                );
                continue;
            }
        }

        StorageVersion::new(3).put::<Pallet<T>>();

        total_weight = total_weight.saturating_add(T::DbWeight::get().reads_writes(0, 1));

		total_weight
	}
}
