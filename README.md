# selector-forge

Ethereum function selectors computed offline with a local Keccak-256. Std only,
no network calls, no dependencies.

## Quick start

```console
$ cargo run --quiet -- transfer(address,uint256)
0xa9059cbb	transfer(address,uint256)
```

Batch a file of signatures, one per line, with `#` comments skipped:

```console
$ cargo run --quiet -- --file examples/selectors.txt --json
{"signature":"transfer(address,uint256)","selector":"0xa9059cbb"}
{"signature":"balanceOf(address)","selector":"0x70a08231"}
{"signature":"approve(address,uint256)","selector":"0x095ea7b3"}
```

## Flags

| Flag | Argument | Meaning |
| --- | --- | --- |
| `-f`, `--file` | `PATH` or `-` | read signatures line by line, `-` reads stdin |
| `--json` | none | one JSON object per selector instead of tab separated text |
| `--expect` | `HEX` | exit 3 unless the first derived selector matches |
| `-h`, `--help` | none | print usage |
| `-V`, `--version` | none | print the crate version |

Positional signatures and `--file` entries can be mixed; file entries are
appended after the positional ones.

## Output

Text mode prints the selector, a tab, then the normalised signature. All
whitespace is stripped before hashing, so `transfer(address, uint256)` and
`transfer(address,uint256)` produce the same selector.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | every signature derived |
| 1 | unreadable file or malformed signature |
| 2 | bad command line |
| 3 | `--expect` mismatch |

## Sample input

```text
# common ERC-20 calls
transfer(address,uint256)
balanceOf(address)
approve(address,uint256)
```

```console
$ cargo run --quiet -- -f examples/selectors.txt
0xa9059cbb	transfer(address,uint256)
0x70a08231	balanceOf(address)
0x095ea7b3	approve(address,uint256)
```

## Tests

```console
$ cargo test
```

The Keccak core is pinned to the empty-string and `abc` vectors; the selector
layer covers whitespace, tuples and bad names.

Source: https://github.com/herake20708/selector-forge
