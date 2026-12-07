//! Pattern: Test Double - a stage that counts everything put on it as checked ([`Shelf`]).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use fs_interfaces::object::Keyed;
use fs_kernel_signing::{Digest, Stage, Staged, Verified, Verifier, VerifyError, VerifyRequest};

use crate::door::digest_of;

struct Signer;

impl Keyed for Signer {
    fn key(&self) -> &'static str {
        "conformance"
    }
}

impl Verifier for Signer {
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        Verified::by(self, request.digest.clone(), "TEST".into()).ok_or(VerifyError::Missing)
    }
}

/// A stage for tests: whatever is put on it counts as checked.
#[derive(Default)]
pub struct Shelf(Mutex<BTreeMap<Digest, Arc<Staged>>>);

impl std::fmt::Debug for Shelf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shelf").finish_non_exhaustive()
    }
}

impl Shelf {
    /// The hash of `bytes`.
    #[must_use]
    pub fn digest(bytes: &[u8]) -> Digest {
        digest_of(bytes)
    }

    /// Puts `bytes` on the stage under their own hash, with a proof for it.
    ///
    /// # Panics
    /// Never: the test signer vouches for every hash.
    pub fn put(&self, bytes: &[u8]) -> Arc<Staged> {
        let digest = Self::digest(bytes);
        let request = VerifyRequest::new(Path::new("test"), &digest);
        let proof = Signer.verify(&request).expect("the test signer vouches");
        self.put_as(digest, Staged::new(proof, bytes.to_vec()))
    }

    /// Takes away what waits under `digest`.
    pub fn take(&self, digest: &Digest) {
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.remove(digest);
    }

    /// Puts `staged` under `key`, whatever it is: a stage that lies.
    pub fn put_as(&self, key: Digest, staged: Staged) -> Arc<Staged> {
        let staged = Arc::new(staged);
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.insert(key, Arc::clone(&staged));
        staged
    }
}

impl Stage for Shelf {
    fn staged(&self, digest: &Digest) -> Option<Arc<Staged>> {
        let waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.get(digest).cloned()
    }
}
