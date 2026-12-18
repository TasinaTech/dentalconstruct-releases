//! The public keys that sign DentalConstruct's update manifests. An update is
//! offered only when its manifest is signed by one of these keys. The private
//! keys never enter this repository. How keys are made, stored and replaced
//! is in docs\update-channel.md.
//!
//! Each entry: the key's name (the manifest's "keyid"), then the public key
//! as X followed by Y, 128 lower-case hex characters.
//! packaging\update-manifest.ps1 reads this file too (so does its copy in
//! the releases repository), and refuses to publish a manifest this build
//! could not verify. Keep one entry per line.
//!
//! To replace a key: add the new key here and ship that release, then sign
//! with the new key. Remove the old line only once no supported release
//! still needs it.

pub const UPDATE_KEYS: &[(&str, &str)] = &[
    ("dc-update-1", "e35a266b08d6f87713c9bb9ab34bc5d77e0beddc8d6c8cbc697d810cec8fa03a60127c2096672d913f0bce3a8a00ad7a32012c156059cad8291ccc74719b386f"),
    // Standby: its private half is kept only in the offline backup, never
    // in Actions. If dc-update-1 is lost or leaks, every copy still accepts
    // a manifest signed with this key (docs\update-channel.md, Keys).
    ("dc-update-2", "a6faa34d29475949cda6242142541b9109b500777a7e8b83c070704c873bfa0edbc8699821d81aab98536b98e89b9abf62071076caeb0ea88b9ad4984984b092"),
];
