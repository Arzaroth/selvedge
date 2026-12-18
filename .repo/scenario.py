from pathlib import Path
from evidence import rust_example

PATHS = ("src/", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml")
WORKLOAD = "500,000 update version comparisons"
NODE = False
SCENE = None


def install():
    pass


def prepare(root):
    return rust_example(root, Path(__file__).with_name("scenes") / "measurement.rs")
