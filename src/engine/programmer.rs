#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radix {
    Hex,
    Dec,
    Oct,
    Bin,
}

impl Radix {
    pub fn base(self) -> u32 {
        match self {
            Radix::Hex => 16,
            Radix::Dec => 10,
            Radix::Oct => 8,
            Radix::Bin => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Radix::Hex => "HEX",
            Radix::Dec => "DEC",
            Radix::Oct => "OCT",
            Radix::Bin => "BIN",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordWidth {
    Bits8,
    Bits16,
    Bits32,
    Bits64,
}

impl WordWidth {
    pub fn bits(self) -> u32 {
        match self {
            WordWidth::Bits8 => 8,
            WordWidth::Bits16 => 16,
            WordWidth::Bits32 => 32,
            WordWidth::Bits64 => 64,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WordWidth::Bits8 => "BYTE (8)",
            WordWidth::Bits16 => "WORD (16)",
            WordWidth::Bits32 => "DWORD (32)",
            WordWidth::Bits64 => "QWORD (64)",
        }
    }

    pub fn next(self) -> Self {
        match self {
            WordWidth::Bits64 => WordWidth::Bits32,
            WordWidth::Bits32 => WordWidth::Bits16,
            WordWidth::Bits16 => WordWidth::Bits8,
            WordWidth::Bits8 => WordWidth::Bits64,
        }
    }

    pub fn mask(self) -> u64 {
        match self {
            WordWidth::Bits8 => 0xFF,
            WordWidth::Bits16 => 0xFFFF,
            WordWidth::Bits32 => 0xFFFF_FFFF,
            WordWidth::Bits64 => u64::MAX,
        }
    }

    /// Sign-extends the masked value according to the selected word width.
    pub fn as_signed(self, raw: u64) -> i64 {
        let masked = raw & self.mask();
        match self {
            WordWidth::Bits8 => (masked as u8) as i8 as i64,
            WordWidth::Bits16 => (masked as u16) as i16 as i64,
            WordWidth::Bits32 => (masked as u32) as i32 as i64,
            WordWidth::Bits64 => masked as i64,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitOp {
    Add,
    Sub,
    Mul,
    Div,
    And,
    Or,
    Xor,
    Shl,
    Shr,
}

impl BitOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BitOp::Add => "+",
            BitOp::Sub => "−",
            BitOp::Mul => "×",
            BitOp::Div => "÷",
            BitOp::And => "AND",
            BitOp::Or => "OR",
            BitOp::Xor => "XOR",
            BitOp::Shl => "<<",
            BitOp::Shr => ">>",
        }
    }
}

pub fn apply_binary_op(op: BitOp, a: u64, b: u64, width: WordWidth) -> Option<u64> {
    let mask = width.mask();
    let sa = width.as_signed(a);
    let sb = width.as_signed(b);
    let res = match op {
        BitOp::Add => sa.wrapping_add(sb) as u64,
        BitOp::Sub => sa.wrapping_sub(sb) as u64,
        BitOp::Mul => sa.wrapping_mul(sb) as u64,
        BitOp::Div => {
            if sb == 0 {
                return None;
            }
            sa.wrapping_div(sb) as u64
        }
        BitOp::And => (a & mask) & (b & mask),
        BitOp::Or => (a & mask) | (b & mask),
        BitOp::Xor => (a & mask) ^ (b & mask),
        BitOp::Shl => {
            let shift = b.min(u64::from(width.bits())) as u32;
            if shift >= width.bits() {
                0
            } else {
                (a & mask).wrapping_shl(shift)
            }
        }
        BitOp::Shr => {
            let shift = b.min(u64::from(width.bits())) as u32;
            if shift >= width.bits() {
                0
            } else {
                (a & mask).wrapping_shr(shift)
            }
        }
    };
    Some(res & mask)
}

pub fn bitwise_not(v: u64, width: WordWidth) -> u64 {
    (!v) & width.mask()
}

pub fn negate(v: u64, width: WordWidth) -> u64 {
    (width.as_signed(v).wrapping_neg() as u64) & width.mask()
}

pub fn toggle_bit(v: u64, bit_index: u32, width: WordWidth) -> u64 {
    if bit_index >= width.bits() {
        return v & width.mask();
    }
    (v ^ (1u64 << bit_index)) & width.mask()
}

pub fn format_radix(v: u64, radix: Radix, width: WordWidth) -> String {
    let masked = v & width.mask();
    match radix {
        Radix::Dec => width.as_signed(masked).to_string(),
        Radix::Hex => group_digits(&format!("{masked:X}"), 4),
        Radix::Oct => group_digits(&format!("{masked:o}"), 3),
        Radix::Bin => {
            let bin = format!("{masked:b}");
            let pad = (4 - (bin.len() % 4)) % 4;
            let padded = format!("{}{bin}", "0".repeat(pad));
            group_digits(&padded, 4)
        }
    }
}

fn group_digits(s: &str, group: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + s.len() / group);
    for (idx, ch) in chars.iter().enumerate() {
        if idx > 0 && (chars.len() - idx).is_multiple_of(group) {
            out.push(' ');
        }
        out.push(*ch);
    }
    out
}

pub fn append_digit(current: u64, digit: u64, radix: Radix, width: WordWidth) -> u64 {
    let base = radix.base() as u64;
    if digit >= base {
        return current & width.mask();
    }
    let next = current.wrapping_mul(base).wrapping_add(digit);
    next & width.mask()
}

pub fn backspace_digit(current: u64, radix: Radix, width: WordWidth) -> u64 {
    let base = radix.base() as u64;
    ((current & width.mask()) / base) & width.mask()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_hex_dec_oct_bin() {
        let v = 0xCAFE_u64;
        assert_eq!(format_radix(v, Radix::Hex, WordWidth::Bits16), "CAFE");
        assert_eq!(format_radix(v, Radix::Dec, WordWidth::Bits16), "-13570");
        assert_eq!(format_radix(v, Radix::Dec, WordWidth::Bits32), "51966");
        assert_eq!(
            format_radix(0b1010_0101, Radix::Bin, WordWidth::Bits8),
            "1010 0101"
        );
    }

    #[test]
    fn bitwise_operations_respect_width() {
        assert_eq!(
            apply_binary_op(BitOp::And, 0xF0, 0x3C, WordWidth::Bits8),
            Some(0x30)
        );
        assert_eq!(
            apply_binary_op(BitOp::Xor, 0xAA, 0xFF, WordWidth::Bits8),
            Some(0x55)
        );
        assert_eq!(bitwise_not(0x0F, WordWidth::Bits8), 0xF0);
        assert_eq!(toggle_bit(0, 3, WordWidth::Bits8), 8);
    }

    #[test]
    fn handles_division_by_zero_safely() {
        assert_eq!(apply_binary_op(BitOp::Div, 42, 0, WordWidth::Bits32), None);
    }
    #[test]
    fn shifts_mask_before_cast_and_saturate_at_width() {
        for width in [
            WordWidth::Bits8,
            WordWidth::Bits16,
            WordWidth::Bits32,
            WordWidth::Bits64,
        ] {
            for count in [u64::from(width.bits()), u64::from(u32::MAX) + 1, u64::MAX] {
                assert_eq!(apply_binary_op(BitOp::Shl, 1, count, width), Some(0));
                assert_eq!(
                    apply_binary_op(BitOp::Shr, width.mask(), count, width),
                    Some(0)
                );
            }
        }
        assert_eq!(
            apply_binary_op(BitOp::Shl, 1, 63, WordWidth::Bits64),
            Some(1 << 63)
        );
        assert_eq!(
            apply_binary_op(BitOp::Shr, 1 << 63, 63, WordWidth::Bits64),
            Some(1)
        );
    }
}
