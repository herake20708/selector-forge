//! Signature normalisation and 4-byte selector derivation.

use crate::keccak::{keccak256, to_hex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    pub signature: String,
    pub bytes: [u8; 4],
}

impl Selector {
    pub fn hex(&self) -> String {
        to_hex(&self.bytes)
    }
}

pub fn normalize(raw: &str) -> Result<String, String> {
    let trimmed: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    if trimmed.is_empty() {
        return Err("empty signature".to_string());
    }
    let open = match trimmed.find('(') {
        Some(index) => index,
        None => return Err(format!("`{trimmed}` has no parameter list")),
    };
    if !trimmed.ends_with(')') {
        return Err(format!("`{trimmed}` does not close its parameter list"));
    }
    let name = &trimmed[..open];
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$') {
        return Err(format!("`{name}` is not a valid function name"));
    }
    let mut depth = 0i32;
    for ch in trimmed.chars() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err(format!("`{trimmed}` closes before it opens"));
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(format!("`{trimmed}` has unbalanced parentheses"));
    }
    Ok(trimmed)
}

pub fn selector(raw: &str) -> Result<Selector, String> {
    let signature = normalize(raw)?;
    let digest = keccak256(signature.as_bytes());
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&digest[..4]);
    Ok(Selector { signature, bytes })
}

#[cfg(test)]
mod tests {
    use super::{normalize, selector};

    #[test]
    fn transfer_matches_the_canonical_selector() {
        assert_eq!(selector("transfer(address,uint256)").unwrap().hex(), "a9059cbb");
    }

    #[test]
    fn whitespace_is_stripped_before_hashing() {
        let padded = selector(" transfer(address, uint256) ").unwrap();
        assert_eq!(padded.signature, "transfer(address,uint256)");
        assert_eq!(padded.hex(), "a9059cbb");
    }

    #[test]
    fn tuple_parameters_produce_eight_hex_digits() {
        assert_eq!(selector("swap((address,uint256),bytes)").unwrap().hex().len(), 8);
    }

    #[test]
    fn missing_parameter_list_is_rejected() {
        assert!(selector("transfer").is_err());
        assert!(normalize("(uint256)").is_err());
    }

    #[test]
    fn unbalanced_parentheses_are_rejected() {
        assert!(normalize("transfer((address)").is_err());
        assert!(normalize("transfer(address,uint256").is_err());
    }
}
