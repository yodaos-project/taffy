//! Run with `sh tests/dimension_serde/check.sh` from the repository root.
use taffy::Dimension;

fn encode(value: Dimension) -> u64 {
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(serde_json::from_str::<Dimension>(&json).unwrap(), value);
    serde_json::from_str(&json).unwrap()
}

fn decode(bits: u64) -> Result<Dimension, serde_json::Error> {
    serde_json::from_str(&bits.to_string())
}

#[cfg(not(feature = "calc"))]
fn mixed_values() -> Vec<u64> {
    use taffy::{ExpandedDimension, MaybeResolve};
    let mut cases = Vec::new();
    for offset in [8.000001, 0.0, -0.0, f32::from_bits(1), f32::from_bits(255), -12.0, f32::MAX, f32::MIN] {
        let size = Dimension::length_percentage(0.5, offset);
        let bits = encode(size);
        let ExpandedDimension::LengthPercentage(p, px) = decode(bits).unwrap().expand() else { panic!() };
        assert_eq!(p, 0.5);
        assert_eq!(px.to_bits(), offset.to_bits());
        assert_eq!(Dimension::from(size.expand()), size);
        assert_eq!(size.maybe_resolve(None, |_, _| unreachable!()), None);
        assert_eq!(size.maybe_resolve(0.0, |_, _| unreachable!()), Some(offset.max(0.0)));
        assert_eq!(size.maybe_resolve(200.0, |_, _| unreachable!()), Some((100.0 + offset).max(0.0)));
        cases.push(bits);
    }
    assert_eq!(cases[0], 4683744717328875520);
    cases
}

fn main() {
    assert_eq!(std::mem::size_of::<Dimension>(), 8);
    let ordinary = [
        Dimension::length(0.5),
        Dimension::percent(-0.25),
        Dimension::auto(),
        Dimension::min_content(),
        Dimension::max_content(),
        Dimension::fit_content(),
        Dimension::fit_content_px(10.0),
        Dimension::fit_content_percent(0.25),
        Dimension::stretch(),
        Dimension::content(),
    ];
    let words = ordinary.map(encode);
    assert_eq!(words[0], (1 << 32) | u64::from(0.5f32.to_bits()));
    assert_eq!(words[1], (5 << 32) | u64::from((-0.25f32).to_bits()));
    assert_eq!(words[2], 3 << 32);
    // Reject opaque tags, nonempty keyword payloads, and nonfinite mixed terms.
    for bits in [4 << 32, 6 << 32, (3 << 32) | 1, 0x7f800100_00000000, 0x00000100_7fc00000] {
        assert!(decode(bits).is_err(), "{bits}");
    }

    #[cfg(feature = "calc")]
    let mixed: Vec<u64> = {
        let handle = taffy::style::CalcHandle::from_bits(8);
        assert!(serde_json::to_string(&Dimension::calc(handle)).is_err());
        assert!(serde_json::to_string(&Dimension::fit_content_calc(handle)).is_err());
        Vec::new()
    };
    #[cfg(not(feature = "calc"))]
    let mixed = mixed_values();

    if let Some(input) = std::env::args().nth(1) {
        let (other, unsupported): (Vec<u64>, Vec<u64>) = serde_json::from_str(&input).unwrap();
        assert_eq!(other, words);
        for (word, expected) in other.into_iter().zip(ordinary) {
            assert_eq!(decode(word).unwrap(), expected);
        }
        assert_eq!(unsupported.len(), if cfg!(feature = "calc") { 8 } else { 0 });
        for word in unsupported {
            assert!(decode(word).is_err(), "unexpectedly decoded {word}");
        }
    }
    println!("{}", serde_json::to_string(&(words, mixed)).unwrap());
}
