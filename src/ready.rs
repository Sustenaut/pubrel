//! `pubrel ready`: what `prepare` would release, and whether it may.
//!
//! `ready` plans the release `prepare` would cut from the commit checked
//! out -- each package, the version it moves from and to, the changes it
//! releases -- and runs every check `prepare` runs before it signs
//! anything: the API check and the security checks `release.json`
//! declares, the quality audit among them. It takes no key, makes no
//! branch, pushes nothing and publishes nothing, so CI can run it on a pull
//! request and say what a release would be and what stands in its way.
//!
//! The plan -- what each package releases, without the commit it is
//! planned from -- has a canonical JSON form, whose SHA-256 names it. A
//! release approved for one plan can be told from a release of another,
//! and `prepare --approved-plan` refuses to cut one whose plan has changed
//! since: a commit that changes nothing the release holds leaves the plan
//! as it was, and a change recorded after the approval does not.

use serde_json::{Value, json};

/// A reason a release cannot be cut: one line that says what, and the
/// output that explains it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// One line: what failed.
    pub reason: String,
    /// The tool's output and what to do next; empty when the reason says
    /// it all.
    pub detail: String,
}

impl Failure {
    /// A failure from a message: its first line is the reason, the rest
    /// the detail.
    #[must_use]
    pub fn from_message(message: &str) -> Self {
        let (reason, detail) = message.split_once('\n').unwrap_or((message, ""));
        Self {
            reason: reason.trim_end().to_owned(),
            detail: detail.trim_end().to_owned(),
        }
    }

    /// The reason and its detail, as `prepare` reports a failure.
    #[must_use]
    pub fn message(&self) -> String {
        if self.detail.is_empty() {
            self.reason.clone()
        } else {
            format!("{}\n{}", self.reason, self.detail)
        }
    }
}

/// Several failures as one message, each with its detail.
#[must_use]
pub fn messages(failures: &[Failure]) -> String {
    failures
        .iter()
        .map(Failure::message)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The canonical form of `plan`: compact JSON with every object's keys in
/// order. `serde_json` keeps an object's keys sorted unless its
/// `preserve_order` feature is on, which pubrel does not enable.
#[must_use]
pub fn canonical(plan: &Value) -> String {
    plan.to_string()
}

/// The SHA-256 of `plan`'s canonical form, in lowercase hex.
#[must_use]
pub fn plan_sha256(plan: &Value) -> String {
    use std::fmt::Write as _;
    let digest = publet_core::HashAlg::Sha2_256.digest(canonical(plan).as_bytes());
    digest.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// What `ready --json` prints: whether the release may be cut, the commit
/// it was planned from, the plan (its `packages`) and the plan's SHA-256
/// when there is one, what each check found, and each failure. The commit
/// stands beside the plan, not in it: a commit that changes nothing the
/// release holds leaves the plan, and its approval, as they were.
#[must_use]
pub fn report(
    commit: &str,
    plan: Option<&Value>,
    results: &[Value],
    failures: &[Failure],
) -> Value {
    json!({
        "ready": failures.is_empty(),
        "commit": commit,
        "packages": plan,
        "plan_sha256": plan.map(plan_sha256),
        "results": results,
        "failures": failures
            .iter()
            .map(|f| json!({"reason": f.reason, "detail": f.detail}))
            .collect::<Vec<_>>(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // covers: ready::Failure::from_message, ready::Failure::message, ready::messages
    #[test]
    fn a_failure_is_one_line_and_its_detail() {
        let f = Failure::from_message("security check `a` failed\nline 1\nline 2\n");
        assert_eq!(f.reason, "security check `a` failed");
        assert_eq!(f.detail, "line 1\nline 2");
        assert_eq!(f.message(), "security check `a` failed\nline 1\nline 2");
        let bare = Failure::from_message("nothing to release");
        assert_eq!(bare.detail, "");
        assert_eq!(bare.message(), "nothing to release");
        assert_eq!(messages(&[f, bare]).lines().count(), 4);
    }

    // covers: ready::canonical, ready::plan_sha256
    // The SHA-256 names the plan, not the order its keys were written in.
    #[test]
    fn a_plan_is_hashed_in_canonical_form() {
        let a = json!({"commit": "abc", "packages": [{"to": "1.0.1", "from": "1.0.0"}]});
        let b: Value = serde_json::from_str(
            r#"{"packages": [{"from": "1.0.0", "to": "1.0.1"}], "commit": "abc"}"#,
        )
        .unwrap();
        assert_eq!(
            canonical(&a),
            r#"{"commit":"abc","packages":[{"from":"1.0.0","to":"1.0.1"}]}"#
        );
        assert_eq!(plan_sha256(&a), plan_sha256(&b));
        // SHA-256 of "{}".
        assert_eq!(
            plan_sha256(&json!({})),
            "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
        );
    }

    // covers: ready::report
    #[test]
    fn a_report_says_ready_only_without_failures() {
        let plan = json!([{"to": "1.0.1"}]);
        let ok = report("abc", Some(&plan), &[], &[]);
        assert_eq!(ok["ready"], true);
        assert_eq!(ok["commit"], "abc");
        assert_eq!(ok["plan_sha256"], plan_sha256(&plan));
        let not = report(
            "abc",
            None,
            &[],
            &[Failure::from_message("nothing to release")],
        );
        assert_eq!(not["ready"], false);
        assert_eq!(not["packages"], Value::Null);
        assert_eq!(not["failures"][0]["reason"], "nothing to release");
    }
}
