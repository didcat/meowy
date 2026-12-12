use super::*;

impl Checker {
    pub(in crate::check) const SHIFT_COUNT: Type = Type::Int {
        bits: 64,
        signed: false,
    };

    pub(in crate::check) fn is_shift(op: &str) -> bool {
        matches!(op, "shl" | "shr")
    }

    pub(super) fn check_shift(&self, ty: &Type, count: &hir::Expr, span: Span) -> Result<()> {
        let Type::Int { bits, .. } = ty else {
            return Err(Self::error(
                "E222",
                format!("integer shift is not defined for {ty:?}"),
                span,
            ));
        };
        Self::shift_count_type(&count.ty, count.span)?;
        if self.reach != FALSE
            && let Some(Constant::Int(value)) = self.constant(count)
        {
            Self::valid_shift_count(value, *bits, span)?;
        }

        Ok(())
    }

    pub(in crate::check) fn shift_count_type(ty: &Type, span: Span) -> Result<()> {
        if *ty != Self::SHIFT_COUNT {
            return Err(Self::error(
                "E212",
                format!("shift count requires usize, found {ty:?}"),
                span,
            ));
        }

        Ok(())
    }

    pub(in crate::check) fn valid_shift_count(value: i128, bits: u32, span: Span) -> Result<()> {
        if !(0..i128::from(bits)).contains(&value) {
            return Err(Self::error(
                "E108",
                format!("shift count {value} must be less than bit width {bits}"),
                span,
            ));
        }

        Ok(())
    }

    pub(super) fn shift_value(op: &str, value: i128, count: i128, ty: &Type) -> Option<i128> {
        let Type::Int { bits, signed } = *ty else {
            return None;
        };
        if !(0..i128::from(bits)).contains(&count) {
            return None;
        }
        if op == "shr" {
            return Some(value >> count);
        }

        let modulus = 1i128 << bits;
        let low = (value << count) & (modulus - 1);
        Some(if signed && low >= modulus / 2 {
            low - modulus
        } else {
            low
        })
    }
}
