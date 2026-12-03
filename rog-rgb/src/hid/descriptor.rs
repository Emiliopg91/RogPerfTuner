//! HID report descriptors.

/// `(usage page, usage)` of the top level collections.
pub fn top_level_usages(descriptor: &[u8]) -> Vec<(u16, u16)> {
    const USAGE_PAGE: u8 = 0x04;
    const USAGE: u8 = 0x08;
    const COLLECTION: u8 = 0xA0;
    const END_COLLECTION: u8 = 0xC0;
    const LONG_ITEM: u8 = 0xFE;

    let mut usages = vec![];
    let (mut page, mut usage, mut depth, mut pos) = (0u16, 0u16, 0usize, 0usize);
    while pos < descriptor.len() {
        let prefix = descriptor[pos];
        if prefix == LONG_ITEM {
            pos += 3 + descriptor.get(pos + 1).copied().unwrap_or(0) as usize;
            continue;
        }
        let size = [0, 1, 2, 4][(prefix & 3) as usize];
        let Some(data) = descriptor.get(pos + 1..pos + 1 + size) else {
            break;
        };
        let value = data.iter().rev().fold(0u32, |v, b| (v << 8) | *b as u32);
        pos += 1 + size;
        // Type (main, global or local) and tag of the item
        match prefix & 0xFC {
            USAGE_PAGE => page = value as u16,
            USAGE => {
                // Usages of 4 bytes carry their page
                if size == 4 {
                    page = (value >> 16) as u16;
                }
                usage = value as u16;
            }
            COLLECTION => {
                if depth == 0 {
                    usages.push((page, usage));
                }
                depth += 1;
                usage = 0;
            }
            END_COLLECTION => {
                depth = depth.saturating_sub(1);
                usage = 0;
            }
            // Main items reset the local state
            item if item & 0x0C == 0 => usage = 0,
            _ => {}
        }
    }
    usages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_top_level_collection() {
        let descriptor = [
            0x06, 0x06, 0xFF, 0x09, 0x01, 0xA1, 0x01, // Page 0xFF06, usage 1, collection
            0x85, 0xEC, 0x09, 0x10, 0xA1, 0x02, 0xC0, // Nested collection
            0x91, 0x02, 0xC0, // Output, end
            0x06, 0x31, 0xFF, 0x09, 0x79, 0xA1, 0x01, 0xC0, // Page 0xFF31, usage 0x79
        ];
        assert_eq!(top_level_usages(&descriptor), [(0xFF06, 0x01), (0xFF31, 0x79)]);
    }

    #[test]
    fn ignores_truncated_descriptors() {
        assert_eq!(top_level_usages(&[0x06, 0x06]), []);
        assert_eq!(top_level_usages(&[0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x27, 0x00]), [(1, 6)]);
    }
}
