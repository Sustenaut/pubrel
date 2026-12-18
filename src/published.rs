//! Published objects, read and checked in-process with `publet-core`.
//!
//! Reading the package publet back -- its version, its release history --
//! and checking a release is signed need only canonical CBOR, content
//! identifiers, and signature checks (ML-DSA-87, and legacy Ed25519), which
//! is what `publet-core` is. So `check`,
//! `tag`, `next` and `changelog` run without `pub`; only `prepare`, which
//! signs, needs it.

use std::fmt::Write as _;
use std::path::PathBuf;

use publet_core::cbor::Value as Cbor;
use publet_core::{Cid, Object, SigAlg};
use serde_json::{Map, Value, json};

use crate::record::Config;
use crate::version::Version;

/// The purpose `pub` signs what it publishes for.
const PURPOSE: &str = "authored";

/// The purpose both keys sign a rotating key object for (publet spec
/// Section 10.5, and `publet_graph::ROTATION_PURPOSE`).
const ROTATION: &str = "rotation";

/// The most rotations followed back from the key `release.json` names.
const MAX_ROTATIONS: usize = 64;

fn path_of(cfg: &Config, cid: &str) -> PathBuf {
    cfg.corpus_dir()
        .join("objects")
        .join(format!("{}.cbor", cid.replace(':', "_")))
}

/// The object `cid` names, from the corpus's objects, after checking the
/// bytes there are the bytes that identifier names.
fn load(cfg: &Config, cid: &str) -> Result<Object, String> {
    let expected: Cid = cid
        .parse()
        .map_err(|_| format!("{cid} is not an identifier"))?;
    let path = path_of(cfg, cid);
    let bytes = std::fs::read(&path).map_err(|_| {
        format!(
            "{cid} is not in {}",
            cfg.corpus_dir().join("objects").display()
        )
    })?;
    let object = Object::parse(&bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .verify(&expected)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(object.into_inner())
}

/// A claim's prose content, from an object's bytes: `None` if the bytes
/// are not an object, or the object is not a `claim.prose`. The bytes are
/// not checked against an identifier; callers only read what a record says.
#[must_use]
pub fn claim_content(bytes: &[u8]) -> Option<String> {
    let unverified = Object::parse(bytes).ok()?;
    let object = unverified.peek();
    if object.kind() != "claim.prose" {
        return None;
    }
    object.body().iter().find_map(|(k, v)| match v {
        Cbor::Text(text) if k == "content" => Some(text.clone()),
        _ => None,
    })
}

/// An object's kind, and its `purpose` if it states one, from its bytes:
/// `None` if they are not an object. Not checked against an identifier.
#[must_use]
pub fn kind_and_purpose(bytes: &[u8]) -> Option<(String, Option<String>)> {
    let unverified = Object::parse(bytes).ok()?;
    let object = unverified.peek();
    let purpose = object.body().iter().find_map(|(k, v)| match v {
        Cbor::Text(text) if k == "purpose" => Some(text.clone()),
        _ => None,
    });
    Some((object.kind().to_owned(), purpose))
}

/// [`claim_content`] of the object `cid` names in the corpus's objects.
#[must_use]
pub fn content_of(cfg: &Config, cid: &str) -> Option<String> {
    claim_content(&std::fs::read(path_of(cfg, cid)).ok()?)
}

/// The object a `sig` object `cid` names in the corpus's objects signs:
/// `None` if it is not a signature there.
#[must_use]
pub fn signature_target(cfg: &Config, cid: &str) -> Option<String> {
    let sig = load(cfg, cid).ok()?;
    (sig.kind() == "sig").then(|| text(&sig, "target").map(str::to_owned))?
}

/// Whether the corpus's objects hold a file for `cid`.
#[must_use]
pub fn held(cfg: &Config, cid: &str) -> bool {
    path_of(cfg, cid).exists()
}

fn to_json(value: &Cbor) -> Value {
    match value {
        Cbor::Uint(n) => json!(n),
        Cbor::Nint(n) => json!(-1 - i128::from(*n)),
        Cbor::Bytes(b) => {
            let hex = b.iter().fold(String::new(), |mut out, x| {
                let _ = write!(out, "{x:02x}");
                out
            });
            json!({ "$bytes": hex })
        }
        Cbor::Text(t) => json!(t),
        Cbor::Array(items) => Value::Array(items.iter().map(to_json).collect()),
        Cbor::Map(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), to_json(v)))
                .collect::<Map<_, _>>(),
        ),
        Cbor::Bool(b) => json!(b),
        // Null, and any kind of value a later protocol adds.
        _ => Value::Null,
    }
}

/// A published object as JSON, in the shape `pub read --json` gives its
/// `object`: the header fields and the body, bytes as `{"$bytes": hex}`.
///
/// # Errors
///
/// Returns a message if `cid` is not an identifier, the corpus's
/// `objects/` holds no file for it, or the file does not parse as an
/// object whose bytes are the ones `cid` names.
pub fn read_object(cfg: &Config, cid: &str) -> Result<Value, String> {
    let object = load(cfg, cid)?;
    let mut out = Map::new();
    out.insert("pub".into(), json!(object.protocol()));
    out.insert("type".into(), json!(object.kind()));
    out.insert("created".into(), json!(object.created()));
    out.insert("author".into(), json!(object.author().to_string()));
    out.insert(
        "body".into(),
        Value::Object(
            object
                .body()
                .iter()
                .map(|(k, v)| (k.clone(), to_json(v)))
                .collect(),
        ),
    );
    if let Some(prev) = object.prev() {
        out.insert("prev".into(), json!(prev.to_string()));
    }
    if let Some(basis) = object.basis() {
        out.insert("basis".into(), json!(basis.to_string()));
    }
    Ok(Value::Object(out))
}

fn text<'a>(object: &'a Object, field: &str) -> Option<&'a str> {
    match object.body().get(field) {
        Some(Cbor::Text(t)) => Some(t),
        _ => None,
    }
}

fn bytes<'a>(object: &'a Object, field: &str) -> Option<&'a [u8]> {
    match object.body().get(field) {
        Some(Cbor::Bytes(b)) => Some(b),
        _ => None,
    }
}

/// A key's algorithm and public key, as its `key` object states them.
type PublicKey = (SigAlg, Vec<u8>);

/// A key's algorithm and public key, from its `key` object: `mldsa87`
/// (ML-DSA-87, what `pub` 0.6 makes new keys with) or `ed25519` (the
/// legacy algorithm, of every key made by an earlier `pub`).
fn public_key(cfg: &Config, key_cid: &str) -> Result<PublicKey, String> {
    let key = load(cfg, key_cid)?;
    let alg = (key.kind() == "key")
        .then(|| text(&key, "alg").and_then(SigAlg::from_id))
        .flatten()
        .ok_or_else(|| format!("{key_cid} is not an mldsa87 or ed25519 key"))?;
    bytes(&key, "pubkey")
        .map(|b| (alg, b.to_vec()))
        .ok_or_else(|| format!("{key_cid} states no public key"))
}

/// Whether a `sig` object in the corpus's objects, by `key_cid`, signs the
/// object `cid` for `purpose` with a signature `public` verifies.
fn signed_by(
    cfg: &Config,
    key_cid: &str,
    (alg, public): &PublicKey,
    cid: &str,
    purpose: &str,
) -> Result<bool, String> {
    let target = load(cfg, cid)?;
    let dir = cfg.corpus_dir().join("objects");
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".cbor") else {
            continue;
        };
        let Ok(sig) = load(cfg, &stem.replace('_', ":")) else {
            continue;
        };
        if sig.kind() != "sig"
            || sig.author().to_string() != key_cid
            || text(&sig, "target") != Some(cid)
        {
            continue;
        }
        let (Some(found), Some(value)) = (text(&sig, "purpose"), bytes(&sig, "value")) else {
            continue;
        };
        // A signature names its algorithm; one that is not its key's cannot
        // be that key's signature.
        if text(&sig, "alg") != Some(alg.id()) {
            continue;
        }
        if publet_core::verify(*alg, public, value, found, purpose, target.bytes()).is_ok() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The key `release.json` names, then each key it rotates from, newest
/// first: (identifier, public key). A rotation is followed only when the
/// newer key's object names the older in `rotates` and is signed, for the
/// rotation purpose, by both keys (publet spec Section 10.5). The chain
/// stops at the first link that is not, or after [`MAX_ROTATIONS`].
fn key_chain(cfg: &Config, key_cid: &str) -> Result<Vec<(String, PublicKey)>, String> {
    let mut chain = vec![(key_cid.to_owned(), public_key(cfg, key_cid)?)];
    while chain.len() <= MAX_ROTATIONS {
        let Some((newest, newest_public)) = chain.last().cloned() else {
            break;
        };
        let Ok(object) = load(cfg, &newest) else {
            break;
        };
        let Some(previous) = text(&object, "rotates").map(str::to_owned) else {
            break;
        };
        if chain.iter().any(|(k, _)| *k == previous) {
            break;
        }
        let Ok(previous_public) = public_key(cfg, &previous) else {
            break;
        };
        if !(signed_by(cfg, &newest, &newest_public, &newest, ROTATION)?
            && signed_by(cfg, &previous, &previous_public, &newest, ROTATION)?)
        {
            break;
        }
        chain.push((previous, previous_public));
    }
    Ok(chain)
}

/// What a release record is checked as: the version it releases, and who
/// approved it, when its security claim records an approval.
#[derive(Debug, Clone, Copy, Default)]
pub struct Signing<'a> {
    /// The version the record belongs to. A key a rotation retired signs
    /// only records of a version older than a release its successor signed.
    /// `None` (no version known) trusts no retired key.
    pub version: Option<&'a Version>,
    /// The GitHub login the release's security claim names as `approved_by`.
    /// When `release.json` enrols `keys`, only that login's keys count.
    pub approved_by: Option<&'a str>,
}

/// The keys a record may be signed by: those `release.json` enrols for the
/// approver, when it enrols `keys` and the release names one; otherwise
/// every key it trusts.
fn trusted_for(cfg: &Config, cid: &str, at: &Signing) -> Result<Vec<String>, String> {
    match at.approved_by {
        Some(login) if !cfg.keys.is_empty() => {
            let keys = cfg.keys_of(login);
            if keys.is_empty() {
                Err(format!(
                    "{cid} is a release approved by {login}, and release.json enrols no key \
                     for {login}"
                ))
            } else {
                Ok(keys.to_vec())
            }
        }
        _ => Ok(cfg.trusted_keys()),
    }
}

/// Whether a key that a rotation retired -- `chain[retired]`, reached from
/// `chain[0]` through the keys before it -- still speaks for a record of
/// `version`: only when a release of a later version is signed by one of
/// the keys that succeeded it. Its authority ends where the history shows
/// its successor at work, by the order of versions, never by a date; the
/// release being cut is the newest, so a retired key never signs it.
fn before_succession(
    cfg: &Config,
    chain: &[(String, PublicKey)],
    retired: usize,
    version: Option<&Version>,
) -> Result<bool, String> {
    let Some(version) = version else {
        return Ok(false);
    };
    for later in crate::record::releases(cfg)
        .iter()
        .filter(|r| r.version > *version)
    {
        for (key, public) in &chain[..retired] {
            if signed_by(cfg, key, public, &later.cid, PURPOSE)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Check `cid` carries a valid signature by a key `release.json` trusts --
/// one it enrols under `keys`, or, when it enrols none, the `key` it names --
/// or by a key one of them rotates from, for a record from before that
/// rotation.
///
/// A key is trusted because the repository names it: a change to it is a
/// change to `release.json`, reviewed like any other. Its public key is
/// read from its own `key` object, whose identifier is checked like every
/// other object's. A rotated key carries the trust back along its chain
/// (see `key_chain`), but only to records of a version older than a
/// release its successor signed (see `before_succession`): a key dropped
/// from `release.json` after its succession signs nothing new.
///
/// When `release.json` enrols `keys` and the release names who approved it
/// (`at.approved_by`), only the keys enrolled for that login count, so a
/// release signed by one person's key cannot claim another's approval.
///
/// If `release.json` names no key, nothing is checked: a warning goes to
/// stderr, and this returns `Ok`.
///
/// # Errors
///
/// Returns a message if the approver has no enrolled key; if a trusted
/// key's object cannot be loaded, is not an `mldsa87` or `ed25519` key, or
/// states no public key; if `cid` cannot be loaded; if the corpus's
/// `objects/` cannot be listed; or if no `sig` object there, by a key that
/// may sign it, targets `cid` with a signature that verifies.
pub fn require_signed(cfg: &Config, cid: &str, at: &Signing) -> Result<(), String> {
    let trusted = trusted_for(cfg, cid, at)?;
    if trusted.is_empty() {
        eprintln!(
            "warning: release.json names no `key` and enrols no `keys`, so {cid}'s signature \
             is not checked; add \"key\": the corpus's author (`author=` in {}/.publet/config)",
            cfg.corpus.display()
        );
        return Ok(());
    }
    let mut rotations = 0;
    let mut retired = Vec::new();
    for key_cid in &trusted {
        let chain = key_chain(cfg, key_cid).map_err(|e| format!("the release key: {e}"))?;
        for (position, (key, public)) in chain.iter().enumerate() {
            if !signed_by(cfg, key, public, cid, PURPOSE)? {
                continue;
            }
            if position == 0 || before_succession(cfg, &chain, position, at.version)? {
                return Ok(());
            }
            retired.push(format!("{key}, which {} succeeded", chain[position - 1].0));
        }
        rotations += chain.len() - 1;
    }
    if let Some(first) = retired.first() {
        return Err(format!(
            "{cid} is signed only by {first}: a key a rotation retired signs only records \
             older than a release its successor signed"
        ));
    }
    let rotated = if rotations > 0 {
        format!(", or by a key it rotates from ({rotations} checked)")
    } else {
        String::new()
    };
    let named = match (trusted.as_slice(), at.approved_by) {
        (all, Some(login)) if !cfg.keys.is_empty() => format!(
            "a key release.json enrols for {login}, who approved it ({})",
            all.join(", ")
        ),
        ([only], _) => format!("{only}, the key release.json names"),
        (all, _) => format!(
            "any of the {} keys release.json trusts ({})",
            all.len(),
            all.join(", ")
        ),
    };
    Err(format!("{cid} has no valid signature by {named}{rotated}"))
}

/// The one ML-DSA-87 key `release.json` enrols for `login`: the key a
/// release that person approved is signed with, through the engine.
///
/// # Errors
///
/// Returns a message if `release.json` enrols no key for `login`, if one
/// of its keys cannot be read as a key, or if it enrols no ML-DSA-87 key
/// for them, or more than one.
pub fn signer(cfg: &Config, login: &str) -> Result<String, String> {
    let enrolled = cfg.keys_of(login);
    if enrolled.is_empty() {
        return Err(format!(
            "release.json enrols no key for {login}; a reviewed pull request adds theirs \
             under `keys`"
        ));
    }
    let mut mldsa = Vec::new();
    for key in enrolled {
        if public_key(cfg, key)?.0 == SigAlg::MlDsa87 {
            mldsa.push(key.as_str());
        }
    }
    match mldsa.as_slice() {
        [one] => Ok((*one).to_owned()),
        [] => Err(format!(
            "release.json enrols no ML-DSA-87 key for {login}, only {}",
            enrolled.join(", ")
        )),
        several => Err(format!(
            "release.json enrols {} ML-DSA-87 keys for {login} ({}); keep one",
            several.len(),
            several.join(", ")
        )),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use publet_core::{HashAlg, cbor::Value as V};

    /// A corpus in a fresh directory, with `release.json` naming `key`.
    fn corpus(key: &Cid) -> (tempdir::Dir, Config) {
        let dir = tempdir::Dir::new();
        std::fs::create_dir_all(dir.0.join("corpus/objects")).unwrap();
        let json = format!(
            r#"{{"name": "demo", "package": "pkg.demo", "tag": "PKG-DEMODE-10-2026",
                "corpus": "corpus", "manifest": {{"kind": "cargo-package", "path": "Cargo.toml"}},
                "code": ["src/"], "key": "{key}"}}"#
        );
        let cfg = Config::parse_all(&dir.0, &json, "release.json")
            .unwrap()
            .remove(0);
        (dir, cfg)
    }

    /// A corpus in a fresh directory, with `release.json` enrolling `keys`
    /// (a JSON object) and naming no single `key`.
    fn enrolling(keys: &str) -> (tempdir::Dir, Config) {
        let dir = tempdir::Dir::new();
        std::fs::create_dir_all(dir.0.join("corpus/objects")).unwrap();
        let json = format!(
            r#"{{"name": "demo", "package": "pkg.demo", "tag": "PKG-DEMODE-10-2026",
                "corpus": "corpus", "manifest": {{"kind": "cargo-package", "path": "Cargo.toml"}},
                "code": ["src/"], "keys": {keys}}}"#
        );
        let cfg = Config::parse_all(&dir.0, &json, "release.json")
            .unwrap()
            .remove(0);
        (dir, cfg)
    }

    fn put(cfg: &Config, bytes: &[u8]) -> Cid {
        let cid = Cid::of(bytes, HashAlg::Sha2_256);
        std::fs::write(path_of(cfg, &cid.to_string()), bytes).unwrap();
        cid
    }

    fn key_bytes(seed: u8, rotates: Option<&Cid>) -> (Vec<u8>, [u8; 32]) {
        key_bytes_with(SigAlg::Ed25519, seed, rotates)
    }

    fn key_bytes_with(alg: SigAlg, seed: u8, rotates: Option<&Cid>) -> (Vec<u8>, [u8; 32]) {
        let secret = [seed; 32];
        let public = publet_core::verifying_key(alg, &secret).unwrap();
        let author = Cid::of(&public, HashAlg::Sha2_256).to_string();
        let mut b = Object::builder("key", &author)
            .created("2026-10-12T00:00:00Z")
            .field("alg", V::Text(alg.id().into()))
            .field("pubkey", V::Bytes(public))
            .field("principal", V::Text("human".into()));
        if let Some(r) = rotates {
            b = b.field("rotates", V::Text(r.to_string()));
        }
        (b.build().unwrap(), secret)
    }

    fn sig_bytes(
        key: &Cid,
        secret: &[u8; 32],
        purpose: &str,
        target: &Cid,
        bytes: &[u8],
    ) -> Vec<u8> {
        sig_bytes_with(SigAlg::Ed25519, key, secret, purpose, target, bytes)
    }

    fn sig_bytes_with(
        alg: SigAlg,
        key: &Cid,
        secret: &[u8; 32],
        purpose: &str,
        target: &Cid,
        bytes: &[u8],
    ) -> Vec<u8> {
        let value = publet_core::sign(alg, secret, purpose, bytes).unwrap();
        Object::builder("sig", &key.to_string())
            .created("2026-10-12T00:00:00Z")
            .field("target", V::Text(target.to_string()))
            .field("alg", V::Text(alg.id().into()))
            .field("value", V::Bytes(value))
            .field("purpose", V::Text(purpose.into()))
            .build()
            .unwrap()
    }

    mod tempdir {
        /// A directory removed when dropped.
        pub(super) struct Dir(pub(super) std::path::PathBuf);
        impl Dir {
            pub(super) fn new() -> Self {
                use std::sync::atomic::{AtomicU64, Ordering};
                static N: AtomicU64 = AtomicU64::new(0);
                let path = std::env::temp_dir().join(format!(
                    "pubrel-test-{}-{}",
                    std::process::id(),
                    N.fetch_add(1, Ordering::Relaxed)
                ));
                std::fs::create_dir_all(&path).unwrap();
                Self(path)
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    // covers: published::require_signed
    // A release signed before a rotation still verifies once release.json
    // names the new key, but only when both keys signed the rotation and
    // the history shows the new key signing a later release.
    #[test]
    fn a_release_signed_by_a_rotated_from_key_verifies() {
        let (old_bytes, old_secret) = key_bytes(1, None);
        let old = Cid::of(&old_bytes, HashAlg::Sha2_256);
        let (new_bytes, new_secret) = key_bytes(2, Some(&old));
        let new = Cid::of(&new_bytes, HashAlg::Sha2_256);
        let (_dir, cfg) = corpus(&new);
        put(&cfg, &old_bytes);
        put(&cfg, &new_bytes);
        let record = Object::builder("claim.prose", &old.to_string())
            .created("2026-10-12T00:00:00Z")
            .field("content", V::Text("demo 0.1.0 is released.".into()))
            .build()
            .unwrap();
        let record_cid = put(&cfg, &record);
        put(
            &cfg,
            &sig_bytes(&old, &old_secret, "authored", &record_cid, &record),
        );
        let cid = record_cid.to_string();

        // The new key alone signed the rotation: the chain stops.
        put(
            &cfg,
            &sig_bytes(&new, &new_secret, "rotation", &new, &new_bytes),
        );
        let refused = require_signed(&cfg, &cid, &Signing::default()).unwrap_err();
        assert!(refused.contains("no valid signature"), "{refused}");

        // A signature by the old key for another purpose is not consent.
        put(
            &cfg,
            &sig_bytes(&old, &old_secret, "authored", &new, &new_bytes),
        );
        assert!(require_signed(&cfg, &cid, &Signing::default()).is_err());

        put(
            &cfg,
            &sig_bytes(&old, &old_secret, "rotation", &new, &new_bytes),
        );
        // Both signed it, but nothing in the history shows the new key at
        // work after 0.1.0, so the old key's 0.1.0 does not count yet.
        let v010 = Version::new(0, 1, 0);
        let retired = require_signed(&cfg, &cid, &as_of(&v010)).unwrap_err();
        assert!(retired.contains("a key a rotation retired"), "{retired}");

        // Once the new key signed 0.2.0, the old key's 0.1.0 verifies.
        release_by(&cfg, SigAlg::Ed25519, &new, &new_secret, "0.2.0");
        assert_eq!(require_signed(&cfg, &cid, &as_of(&v010)), Ok(()));
    }

    // covers: published::require_signed, published::before_succession
    // A key a rotation retired signs nothing after its successor's first
    // release: a 0.3.0 by the old key, after the new key's 0.2.0, is
    // refused, and so is one of a version the history cannot place.
    #[test]
    fn a_retired_key_signing_after_the_rotation_is_refused() {
        let (old_bytes, old_secret) = key_bytes(31, None);
        let old = Cid::of(&old_bytes, HashAlg::Sha2_256);
        let (new_bytes, new_secret) = key_bytes_with(SigAlg::MlDsa87, 32, Some(&old));
        let new = Cid::of(&new_bytes, HashAlg::Sha2_256);
        let (_dir, cfg) = enrolling(&format!(r#"{{"octo-cat": ["{new}"]}}"#));
        put(&cfg, &old_bytes);
        put(&cfg, &new_bytes);
        put(
            &cfg,
            &sig_bytes_with(
                SigAlg::MlDsa87,
                &new,
                &new_secret,
                "rotation",
                &new,
                &new_bytes,
            ),
        );
        put(
            &cfg,
            &sig_bytes(&old, &old_secret, "rotation", &new, &new_bytes),
        );
        let v010 = release_by(&cfg, SigAlg::Ed25519, &old, &old_secret, "0.1.0");
        release_by(&cfg, SigAlg::MlDsa87, &new, &new_secret, "0.2.0");
        let v030 = release_by(&cfg, SigAlg::Ed25519, &old, &old_secret, "0.3.0");

        let (one, three) = (Version::new(0, 1, 0), Version::new(0, 3, 0));
        assert_eq!(
            require_signed(&cfg, &v010.to_string(), &as_of(&one)),
            Ok(())
        );
        let refused = require_signed(&cfg, &v030.to_string(), &as_of(&three)).unwrap_err();
        assert!(
            refused.contains(&format!("signed only by {old}, which {new} succeeded")),
            "{refused}"
        );
        assert!(require_signed(&cfg, &v010.to_string(), &Signing::default()).is_err());
    }

    // covers: published::require_signed, published::trusted_for
    // With keys enrolled, a release that names its approver counts only a
    // signature by a key enrolled for that login: login A's key with
    // approved_by b is refused, b's own key is not, and an approver with no
    // key enrolled is refused by name.
    #[test]
    fn a_release_approved_by_one_login_and_signed_by_another_is_refused() {
        let (a_bytes, a_secret) = key_bytes_with(SigAlg::MlDsa87, 41, None);
        let a = Cid::of(&a_bytes, HashAlg::Sha2_256);
        let (b_bytes, b_secret) = key_bytes_with(SigAlg::MlDsa87, 42, None);
        let b = Cid::of(&b_bytes, HashAlg::Sha2_256);
        let (_dir, cfg) = enrolling(&format!(r#"{{"a": ["{a}"], "b": ["{b}"]}}"#));
        put(&cfg, &a_bytes);
        put(&cfg, &b_bytes);
        let by_a = release_by(&cfg, SigAlg::MlDsa87, &a, &a_secret, "0.1.0").to_string();
        let v = Version::new(0, 1, 0);
        let approved = |login| Signing {
            version: Some(&v),
            approved_by: Some(login),
        };

        assert_eq!(require_signed(&cfg, &by_a, &approved("a")), Ok(()));
        // GitHub logins are compared without case.
        assert_eq!(require_signed(&cfg, &by_a, &approved("A")), Ok(()));
        let refused = require_signed(&cfg, &by_a, &approved("b")).unwrap_err();
        assert!(
            refused.contains(&format!(
                "a key release.json enrols for b, who approved it ({b})"
            )),
            "{refused}"
        );
        let by_b = release_by(&cfg, SigAlg::MlDsa87, &b, &b_secret, "0.1.1").to_string();
        assert_eq!(require_signed(&cfg, &by_b, &approved("b")), Ok(()));
        let stranger = require_signed(&cfg, &by_a, &approved("mona")).unwrap_err();
        assert!(
            stranger.contains("approved by mona, and release.json enrols no key for mona"),
            "{stranger}"
        );
        // Without an approver, any enrolled key still counts.
        assert_eq!(require_signed(&cfg, &by_a, &Signing::default()), Ok(()));
    }

    // covers: published::require_signed
    // An ML-DSA-87 release key's signature verifies, on a sha2-384 record;
    // the same bytes under the name of another algorithm do not.
    #[test]
    fn an_mldsa87_release_key_verifies_and_its_algorithm_must_match() {
        let (key_bytes, secret) = key_bytes_with(SigAlg::MlDsa87, 5, None);
        let key = Cid::of(&key_bytes, HashAlg::Sha2_256);
        let (_dir, cfg) = corpus(&key);
        put(&cfg, &key_bytes);
        let record = Object::builder("claim.prose", &key.to_string())
            .created("2026-12-16T00:00:00Z")
            .field("content", V::Text("demo 0.2.0 is released.".into()))
            .build()
            .unwrap();
        let record_cid = Cid::of(&record, HashAlg::Sha2_384);
        std::fs::write(path_of(&cfg, &record_cid.to_string()), &record).unwrap();
        let cid = record_cid.to_string();
        assert!(cid.starts_with("pub:sha2-384:"), "{cid}");

        let value = publet_core::sign(SigAlg::MlDsa87, &secret, "authored", &record).unwrap();
        let mislabelled = Object::builder("sig", &key.to_string())
            .created("2026-12-16T00:00:00Z")
            .field("target", V::Text(cid.clone()))
            .field("alg", V::Text("ed25519".into()))
            .field("value", V::Bytes(value))
            .field("purpose", V::Text("authored".into()))
            .build()
            .unwrap();
        put(&cfg, &mislabelled);
        assert!(require_signed(&cfg, &cid, &Signing::default()).is_err());

        put(
            &cfg,
            &sig_bytes_with(
                SigAlg::MlDsa87,
                &key,
                &secret,
                "authored",
                &record_cid,
                &record,
            ),
        );
        assert_eq!(require_signed(&cfg, &cid, &Signing::default()), Ok(()));
    }

    // covers: published::require_signed
    // The succession a package's key makes: an ML-DSA-87 key that rotates
    // from the legacy Ed25519 one, both signing the rotation. Releases the
    // Ed25519 key signed before the new key's first still verify once
    // release.json names the new key.
    #[test]
    fn a_legacy_ed25519_release_verifies_after_succession_to_mldsa87() {
        let (old_bytes, old_secret) = key_bytes(6, None);
        let old = Cid::of(&old_bytes, HashAlg::Sha2_256);
        let (new_bytes, new_secret) = key_bytes_with(SigAlg::MlDsa87, 7, Some(&old));
        let new = Cid::of(&new_bytes, HashAlg::Sha2_256);
        let (_dir, cfg) = corpus(&new);
        put(&cfg, &old_bytes);
        put(&cfg, &new_bytes);
        let record = Object::builder("claim.prose", &old.to_string())
            .created("2026-10-12T00:00:00Z")
            .field("content", V::Text("demo 0.1.0 is released.".into()))
            .build()
            .unwrap();
        let record_cid = put(&cfg, &record);
        put(
            &cfg,
            &sig_bytes(&old, &old_secret, "authored", &record_cid, &record),
        );
        let cid = record_cid.to_string();
        assert!(require_signed(&cfg, &cid, &Signing::default()).is_err());

        put(
            &cfg,
            &sig_bytes_with(
                SigAlg::MlDsa87,
                &new,
                &new_secret,
                "rotation",
                &new,
                &new_bytes,
            ),
        );
        put(
            &cfg,
            &sig_bytes(&old, &old_secret, "rotation", &new, &new_bytes),
        );
        release_by(&cfg, SigAlg::MlDsa87, &new, &new_secret, "0.2.0");
        let v010 = Version::new(0, 1, 0);
        assert_eq!(require_signed(&cfg, &cid, &as_of(&v010)), Ok(()));
    }

    // covers: published::require_signed
    // A record signed by a key the release key does not rotate from is
    // refused, and says how many rotations it followed.
    #[test]
    fn a_key_outside_the_chain_is_refused() {
        let (stranger_bytes, stranger_secret) = key_bytes(3, None);
        let stranger = Cid::of(&stranger_bytes, HashAlg::Sha2_256);
        let (key, _) = key_bytes(4, None);
        let key_cid = Cid::of(&key, HashAlg::Sha2_256);
        let (_dir, cfg) = corpus(&key_cid);
        put(&cfg, &key);
        put(&cfg, &stranger_bytes);
        let record = Object::builder("claim.prose", &stranger.to_string())
            .created("2026-10-12T00:00:00Z")
            .field("content", V::Text("demo 0.1.0 is released.".into()))
            .build()
            .unwrap();
        let record_cid = put(&cfg, &record);
        put(
            &cfg,
            &sig_bytes(
                &stranger,
                &stranger_secret,
                "authored",
                &record_cid,
                &record,
            ),
        );
        let refused =
            require_signed(&cfg, &record_cid.to_string(), &Signing::default()).unwrap_err();
        assert!(refused.ends_with("the key release.json names"), "{refused}");
    }

    // covers: published::kind_and_purpose
    #[test]
    fn kind_and_purpose_read_from_bytes() {
        let (key, secret) = key_bytes(5, None);
        let cid = Cid::of(&key, HashAlg::Sha2_256);
        assert_eq!(kind_and_purpose(&key), Some(("key".to_owned(), None)));
        let sig = sig_bytes(&cid, &secret, "rotation", &cid, &key);
        assert_eq!(
            kind_and_purpose(&sig),
            Some(("sig".to_owned(), Some("rotation".to_owned())))
        );
        assert_eq!(kind_and_purpose(b"not an object"), None);
    }

    /// A release claim of `version`, authored and signed by `key`, as
    /// `record::releases` reads one back: its identifier.
    fn release_by(cfg: &Config, alg: SigAlg, key: &Cid, secret: &[u8; 32], version: &str) -> Cid {
        let record = Object::builder("claim.prose", &key.to_string())
            .created("2026-12-17T00:00:00Z")
            .field(
                "content",
                V::Text(format!(
                    "demo {version} was released on 2026-12-17 from commit abc1234 with these changes."
                )),
            )
            .build()
            .unwrap();
        let cid = put(cfg, &record);
        put(
            cfg,
            &sig_bytes_with(alg, key, secret, "authored", &cid, &record),
        );
        cid
    }

    /// Checked as a record of `version`, with no approver.
    fn as_of(version: &Version) -> Signing<'_> {
        Signing {
            version: Some(version),
            approved_by: None,
        }
    }

    /// A claim authored by `author`, put in the corpus: its identifier and bytes.
    fn claim(cfg: &Config, author: &Cid) -> (Cid, Vec<u8>) {
        let record = Object::builder("claim.prose", &author.to_string())
            .created("2026-12-16T00:00:00Z")
            .field("content", V::Text("a release".into()))
            .build()
            .unwrap();
        (put(cfg, &record), record)
    }

    // covers: published::require_signed
    // Keys enrolled by login: a release signed by any of them counts, and
    // one signed by none names every key it was checked against.
    #[test]
    fn a_release_signed_by_any_enrolled_key_verifies() {
        let (laptop_bytes, _) = key_bytes(11, None);
        let laptop = Cid::of(&laptop_bytes, HashAlg::Sha2_256);
        let (kms_bytes, kms_secret) = key_bytes_with(SigAlg::MlDsa87, 12, None);
        let kms = Cid::of(&kms_bytes, HashAlg::Sha2_256);
        let (other_bytes, _) = key_bytes_with(SigAlg::MlDsa87, 13, None);
        let other = Cid::of(&other_bytes, HashAlg::Sha2_256);
        let (_dir, cfg) = enrolling(&format!(
            r#"{{"octo-cat": ["{laptop}", "{kms}"], "mona": ["{other}"]}}"#
        ));
        for bytes in [&laptop_bytes, &kms_bytes, &other_bytes] {
            put(&cfg, bytes);
        }
        let (cid, record) = claim(&cfg, &kms);
        let refused = require_signed(&cfg, &cid.to_string(), &Signing::default()).unwrap_err();
        assert!(
            refused.contains("any of the 3 keys release.json trusts"),
            "{refused}"
        );
        put(
            &cfg,
            &sig_bytes_with(
                SigAlg::MlDsa87,
                &kms,
                &kms_secret,
                "authored",
                &cid,
                &record,
            ),
        );
        assert_eq!(
            require_signed(&cfg, &cid.to_string(), &Signing::default()),
            Ok(())
        );
    }

    // covers: published::require_signed
    // An enrolled key that is not a key stops the check, as `key` does.
    #[test]
    fn an_enrolled_key_that_is_not_a_key_fails() {
        let (key_bytes_, _) = key_bytes(14, None);
        let key = Cid::of(&key_bytes_, HashAlg::Sha2_256);
        let (_dir, cfg) = enrolling(r#"{"octo-cat": ["pub:sha2-256:aaaa"]}"#);
        put(&cfg, &key_bytes_);
        let (cid, _) = claim(&cfg, &key);
        let refused = require_signed(&cfg, &cid.to_string(), &Signing::default()).unwrap_err();
        assert!(refused.starts_with("the release key:"), "{refused}");
    }

    // covers: published::signer
    #[test]
    fn the_signer_is_the_one_mldsa87_key_enrolled_for_a_login() {
        let (laptop_bytes, _) = key_bytes(21, None);
        let laptop = Cid::of(&laptop_bytes, HashAlg::Sha2_256);
        let (kms_bytes, _) = key_bytes_with(SigAlg::MlDsa87, 22, None);
        let kms = Cid::of(&kms_bytes, HashAlg::Sha2_256);
        let (second_bytes, _) = key_bytes_with(SigAlg::MlDsa87, 23, None);
        let second = Cid::of(&second_bytes, HashAlg::Sha2_256);
        let (_dir, cfg) = enrolling(&format!(
            r#"{{"octo-cat": ["{laptop}", "{kms}"], "mona": ["{laptop}"],
                 "hubot": ["{kms}", "{second}"]}}"#
        ));
        for bytes in [&laptop_bytes, &kms_bytes, &second_bytes] {
            put(&cfg, bytes);
        }
        assert_eq!(signer(&cfg, "octo-cat"), Ok(kms.to_string()));
        // GitHub logins are compared without case.
        assert_eq!(signer(&cfg, "Octo-Cat"), Ok(kms.to_string()));
        let none = signer(&cfg, "mona").unwrap_err();
        assert!(none.contains("enrols no ML-DSA-87 key for mona"), "{none}");
        let several = signer(&cfg, "hubot").unwrap_err();
        assert!(
            several.contains("enrols 2 ML-DSA-87 keys for hubot"),
            "{several}"
        );
        let stranger = signer(&cfg, "stranger").unwrap_err();
        assert!(
            stranger.contains("enrols no key for stranger"),
            "{stranger}"
        );
    }
}
