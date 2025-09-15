use std::collections::{BTreeMap, BTreeSet};
use resolc::test_utils::build_solidity;

fn main() {
    let source_code = r#"
    // SPDX-License-Identifier: MIT
    pragma solidity ^0.8.22;

    contract Flipper {
        bool private value;

        constructor(bool initialValue) {
            value = initialValue;
        }

        function flip() public {
            value = !value;
        }

        function get() public view returns (bool) {
            return value;
        }
    }
    "#;
    let mut sources = BTreeMap::new();
    sources.insert("./test.sol".to_owned(), source_code.to_owned());

    let mut remappings = BTreeSet::new();
    remappings.insert("libraries/default/=./".to_owned());

    let output = build_solidity(
        sources,
        BTreeMap::new(),
        Some(remappings),
        revive_llvm_context::OptimizerSettings::cycles(),
    )
    .expect("Test failure");

    println!("{:?}",output)
}
