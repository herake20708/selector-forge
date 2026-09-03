//! Line oriented input for batch runs.

use std::fs::File;
use std::io::{self, BufRead, BufReader};

pub fn open(path: &str) -> io::Result<Box<dyn BufRead>> {
    if path == "-" {
        Ok(Box::new(BufReader::new(io::stdin())))
    } else {
        Ok(Box::new(BufReader::new(File::open(path)?)))
    }
}

pub fn collect<R: BufRead>(reader: R) -> io::Result<Vec<String>> {
    let mut out = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let text = line.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        out.push(text.to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::collect;
    use std::io::Cursor;

    #[test]
    fn comments_and_blank_lines_are_skipped() {
        let input = Cursor::new("# erc20\ntransfer(address,uint256)\n\n  \nbalanceOf(address)\n");
        let lines = collect(input).unwrap();
        assert_eq!(lines, vec!["transfer(address,uint256)", "balanceOf(address)"]);
    }

    #[test]
    fn trailing_whitespace_is_trimmed() {
        let input = Cursor::new("approve(address,uint256)   \n");
        assert_eq!(collect(input).unwrap(), vec!["approve(address,uint256)"]);
    }
}
