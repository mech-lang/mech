import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
CHECKER = ROOT / "scripts/check-warning-policy.py"


class WarningPolicyTests(unittest.TestCase):
    def fixture(self, source: str, lint_exceptions: list[dict]) -> Path:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        (root / ".cargo").mkdir()
        (root / "scripts").mkdir()
        (root / "src").mkdir()
        (root / ".cargo/config.toml").write_text(
            'rustflags = ["-D", "warnings"]\n'
            'rustdocflags = ["-D", "warnings"]\n',
            encoding="utf-8",
        )
        (root / "scripts/warning-exceptions.json").write_text(
            json.dumps(
                {
                    "schema_version": 2,
                    "policy_release": "0.4.0",
                    "lint_exceptions": lint_exceptions,
                    "deprecated_apis": [],
                }
            ),
            encoding="utf-8",
        )
        (root / "src/lib.rs").write_text(source, encoding="utf-8")
        return root

    def run_checker(self, root: Path) -> subprocess.CompletedProcess[str]:
        environment = dict(os.environ)
        environment["WARNING_POLICY_ROOT"] = str(root)
        return subprocess.run(
            ["python3", str(CHECKER)],
            env=environment,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )

    def test_structural_scan_ignores_comments_and_literals(self):
        reason = "frozen compatibility name"
        root = self.fixture(
            f'''// #[allow(dead_code)]
const TEXT: &str = r##"#[expect(unused_variables)]"##;
#[cfg_attr(any(), doc = "allow(dead_code), expect(unused_variables), deprecated")]
#[expect(non_upper_case_globals, reason = "{reason}")]
pub const OldName: usize = 1;
''',
            [
                {
                    "directive": "expect",
                    "expires_release": "1.0.0",
                    "expiry_condition": "remove after the compatibility window",
                    "introduced_release": "0.4.0",
                    "lint": "non_upper_case_globals",
                    "occurrences": 1,
                    "owner": "test owner",
                    "path": "src/lib.rs",
                    "production_or_test": "production",
                    "reason": reason,
                }
            ],
        )
        process = self.run_checker(root)
        self.assertEqual(process.returncode, 0, process.stderr)

    def test_unreviewed_exception_is_rejected(self):
        for spelling in ("allow", "r#allow"):
            with self.subTest(spelling=spelling):
                root = self.fixture(f"#[{spelling}(dead_code)]\nfn hidden() {{}}\n", [])
                process = self.run_checker(root)
                self.assertNotEqual(process.returncode, 0)
                self.assertIn("must name one lint and a literal reason", process.stderr)

    def upstream_fixture(self):
        root = self.fixture("fn maintained() {}\n", [])
        path = root / "vendor/upstream/src/lib.rs"
        path.parent.mkdir(parents=True)
        path.write_text("#![allow(dead_code)]\nfn upstream_helper() {}\n")
        contract = root / "scripts/warning-exceptions.json"
        data = json.loads(contract.read_text())
        data["upstream_attributes"] = [{
            "path": path.relative_to(root).as_posix(),
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            "attributes": ["#![allow(dead_code)]"],
            "owner": "test upstream owner",
        }]
        contract.write_text(json.dumps(data))
        return root, path

    def snapshot_fixture(self):
        root, original = self.upstream_fixture()
        folder = root / "hosts/gpu/tests/fixtures/polybench/qualification/example"
        folder.mkdir(parents=True)
        source = original.rename(folder / "worker.rs")
        contract = root / "scripts/warning-exceptions.json"
        data = json.loads(contract.read_text())
        entry, = data.pop("upstream_attributes")
        del entry["path"]
        entry["paths"] = [source.relative_to(root).as_posix()]
        data["polybench_snapshots"] = [entry]
        contract.write_text(json.dumps(data))
        return root, source, contract

    def test_snapshot_pins_require_exact_bytes_path_and_presence(self):
        root, path, _ = self.snapshot_fixture()
        control = self.run_checker(root)
        self.assertEqual(control.returncode, 0, control.stderr)
        code = path.read_text()
        path.write_text(code + "fn other() {}\n")
        self.assertIn("pinned upstream source changed", self.run_checker(root).stderr)
        path.write_text(code)
        extra = path.with_name("other.rs")
        extra.write_text(code)
        self.assertIn("must name one lint", self.run_checker(root).stderr)
        extra.unlink()
        path.unlink()
        self.assertIn("attribute inventory differs", self.run_checker(root).stderr)

    def test_snapshot_pins_cannot_cover_maintained_code_or_other_attributes(self):
        root, _, contract = self.snapshot_fixture()
        data = json.loads(contract.read_text())
        pin = data["polybench_snapshots"][0]
        pin["paths"] = ["src/lib.rs"]
        contract.write_text(json.dumps(data))
        self.assertIn("PolyBench snapshot source", self.run_checker(root).stderr)
        pin["attributes"] = ["#![allow(warnings)]"]
        contract.write_text(json.dumps(data))
        self.assertIn("unreviewed PolyBench", self.run_checker(root).stderr)

    def test_exact_upstream_policy_is_retained(self):
        root, _ = self.upstream_fixture()
        process = self.run_checker(root)
        self.assertEqual(process.returncode, 0, process.stderr)

    def test_changed_upstream_source_requires_reaudit(self):
        root, path = self.upstream_fixture()
        path.write_text(path.read_text() + "fn changed() {}\n")
        process = self.run_checker(root)
        self.assertNotEqual(process.returncode, 0)
        self.assertIn("pinned upstream source changed", process.stderr)

    def test_upstream_pin_cannot_exempt_maintained_source(self):
        root, _ = self.upstream_fixture()
        contract = root / "scripts/warning-exceptions.json"
        data = json.loads(contract.read_text())
        data["upstream_attributes"][0]["path"] = "src/lib.rs"
        contract.write_text(json.dumps(data))
        process = self.run_checker(root)
        self.assertNotEqual(process.returncode, 0)
        self.assertIn("vendor source", process.stderr)

    def test_stale_upstream_attribute_inventory_is_rejected(self):
        root, _ = self.upstream_fixture()
        contract = root / "scripts/warning-exceptions.json"
        data = json.loads(contract.read_text())
        data["upstream_attributes"][0]["attributes"].append("#![allow(unused_imports)]")
        contract.write_text(json.dumps(data))
        process = self.run_checker(root)
        self.assertNotEqual(process.returncode, 0)
        self.assertIn("upstream attribute inventory differs", process.stderr)

    def test_conditional_policy_directives_are_rejected_recursively(self):
        cases = {
            "allow": "#[r#cfg_attr(any(), r#allow(dead_code))]\nfn hidden() {}\n",
            "expect": "#[cfg_attr(any(), r#expect(dead_code))]\nfn hidden() {}\n",
            "deprecated": (
                "#[cfg_attr(any(), r#cfg_attr(all(), r#deprecated(note = \"old\")))]\n"
                "pub fn old() {}\n"
            ),
        }
        for directive, source in cases.items():
            with self.subTest(directive=directive):
                root = self.fixture(source, [])
                process = self.run_checker(root)
                self.assertNotEqual(process.returncode, 0)
                self.assertIn(
                    f"conditional {directive} in cfg_attr is not permitted",
                    process.stderr,
                )

    def test_macro_indirected_conditional_attribute_is_rejected(self):
        root = self.fixture(
            """macro_rules! hidden_with {
    ($policy:meta) => {
        #[cfg_attr(all(), $policy)]
        fn hidden() {}
    };
}
hidden_with!(allow(dead_code));
""",
            [],
        )
        process = self.run_checker(root)
        self.assertNotEqual(process.returncode, 0)
        self.assertIn("indirect or unparseable attribute in cfg_attr", process.stderr)

    def test_deprecation_with_closing_bracket_in_note_is_audited(self):
        root = self.fixture(
            '#[r#deprecated(note = "] retires this API")]\npub fn old() {}\n',
            [],
        )
        process = self.run_checker(root)
        self.assertNotEqual(process.returncode, 0)
        self.assertIn("reviewed deprecations differ", process.stderr)

    def test_source_directory_named_target_is_not_skipped(self):
        root = self.fixture("#[path = \"target/hidden.rs\"]\nmod hidden;\n", [])
        target = root / "src/target"
        target.mkdir()
        (target / "hidden.rs").write_text(
            "#[allow(dead_code)]\nfn hidden() {}\n",
            encoding="utf-8",
        )
        process = self.run_checker(root)
        self.assertNotEqual(process.returncode, 0)
        self.assertIn("src/target/hidden.rs", process.stderr)

    def test_expired_production_exception_is_rejected(self):
        reason = "temporary production debt"
        root = self.fixture(
            f'#[expect(dead_code, reason = "{reason}")]\nfn hidden() {{}}\n',
            [
                {
                    "directive": "expect",
                    "expires_release": "0.4.0",
                    "expiry_condition": "remove before v0.4 ships",
                    "introduced_release": "0.3.0",
                    "lint": "dead_code",
                    "occurrences": 1,
                    "owner": "test owner",
                    "path": "src/lib.rs",
                    "production_or_test": "production",
                    "reason": reason,
                }
            ],
        )

        process = self.run_checker(root)

        self.assertNotEqual(process.returncode, 0)
        self.assertIn("expired production warning exception", process.stderr)

    def test_expired_test_exception_does_not_block_a_release(self):
        reason = "temporary test debt"
        root = self.fixture(
            f'#[expect(dead_code, reason = "{reason}")]\nfn hidden() {{}}\n',
            [
                {
                    "directive": "expect",
                    "expires_release": "0.4.0",
                    "expiry_condition": "remove when the test is reorganized",
                    "introduced_release": "0.3.0",
                    "lint": "dead_code",
                    "occurrences": 1,
                    "owner": "test owner",
                    "path": "src/lib.rs",
                    "production_or_test": "test",
                    "reason": reason,
                }
            ],
        )

        process = self.run_checker(root)

        self.assertEqual(process.returncode, 0, process.stderr)


if __name__ == "__main__":
    unittest.main()
