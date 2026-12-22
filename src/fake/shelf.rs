//! Pattern: Test Double - a stage that counts everything put on it as checked ([`Shelf`]).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use fs_kernel_interfaces::object::Keyed;
use fs_kernel_signing::{
    CheckedName, Digest, Fingerprint, Purpose, Stage, Staged, Verified, Verifier, VerifyError,
    VerifyRequest,
};

struct Signer;

impl Keyed for Signer {
    fn key(&self) -> &'static str {
        "conformance"
    }
}

impl Verifier for Signer {
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        Verified::by(
            self,
            request.digest.clone(),
            Fingerprint::parse(&"0".repeat(40)).expect("a fingerprint"),
        )
        .ok_or(VerifyError::Missing)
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
        Digest::of(bytes)
    }

    /// Puts `bytes` on the stage under their own hash, with a proof for it.
    ///
    /// # Panics
    /// Never: the test signer vouches for every hash.
    pub fn put(&self, bytes: &[u8]) -> Arc<Staged> {
        let digest = Self::digest(bytes);
        let purpose = Purpose::parse("package").expect("a purpose");
        let request = VerifyRequest::new(Path::new("test"), &digest, &purpose);
        let proof = Signer.verify(&request).expect("the test signer vouches");
        let staged = Staged::new(proof, bytes.to_vec())
            .expect("the test signer vouches for the hash of these bytes");
        self.put_as(digest, staged)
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
