use resolc::test_utils::compile_evm_deploy_code;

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

    // Compile EVM deployable bytecode
    let bytecode = compile_evm_deploy_code("Flipper", source_code, false);

    println!(
        "Compiled Flipper contract bytecode (hex): {}",
        hex::encode(bytecode)
    );
}
