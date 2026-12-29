#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoanResult {
    pub monthly_emi: f64,
    pub total_payment: f64,
    pub total_interest: f64,
    pub interest_share_pct: f64,
}

pub fn calculate_loan(principal: f64, annual_rate_pct: f64, months: u32) -> Option<LoanResult> {
    if !principal.is_finite() || !annual_rate_pct.is_finite() || principal <= 0.0 || months == 0 {
        return None;
    }
    if annual_rate_pct < 0.0 {
        return None;
    }

    let n = months as f64;
    let r = annual_rate_pct / 12.0 / 100.0;
    // 1 - (1+r)^(-n) via log1p/expm1 avoids cancellation near zero
    // and overflow of (1+r)^n for long terms.
    let monthly_emi = if r == 0.0 {
        principal / n
    } else {
        let denominator = -(-n * r.ln_1p()).exp_m1();
        principal * (r / denominator)
    };
    let total_payment = if r == 0.0 { principal } else { monthly_emi * n };
    let total_interest = (total_payment - principal).max(0.0);
    let interest_share_pct = if total_payment > 0.0 {
        (total_interest / total_payment) * 100.0
    } else {
        0.0
    };
    if ![
        monthly_emi,
        total_payment,
        total_interest,
        interest_share_pct,
    ]
    .iter()
    .all(|value| value.is_finite())
        || monthly_emi <= 0.0
        || total_payment <= 0.0
    {
        return None;
    }

    Some(LoanResult {
        monthly_emi,
        total_payment,
        total_interest,
        interest_share_pct,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiscountResult {
    pub savings: f64,
    pub subtotal: f64,
    pub tax_amount: f64,
    pub final_price: f64,
}

pub fn calculate_discount(price: f64, discount_pct: f64, tax_pct: f64) -> Option<DiscountResult> {
    if !price.is_finite()
        || !discount_pct.is_finite()
        || !tax_pct.is_finite()
        || price < 0.0
        || !(0.0..=100.0).contains(&discount_pct)
        || tax_pct < 0.0
    {
        return None;
    }

    let savings = price * (discount_pct / 100.0);
    let subtotal = price - savings;
    let tax_amount = subtotal * (tax_pct / 100.0);
    let final_price = subtotal + tax_amount;

    if ![savings, subtotal, tax_amount, final_price]
        .iter()
        .all(|v| v.is_finite())
    {
        return None;
    }
    Some(DiscountResult {
        savings,
        subtotal,
        tax_amount,
        final_price,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitResult {
    pub tip_amount: f64,
    pub total_bill: f64,
    pub per_person: f64,
}

pub fn calculate_tip_split(bill: f64, tip_pct: f64, people: u32) -> Option<SplitResult> {
    if !bill.is_finite() || !tip_pct.is_finite() || bill < 0.0 || tip_pct < 0.0 || people == 0 {
        return None;
    }
    let tip_amount = bill * (tip_pct / 100.0);
    let total_bill = bill + tip_amount;
    let per_person = total_bill / (people as f64);

    if ![tip_amount, total_bill, per_person]
        .iter()
        .all(|v| v.is_finite())
    {
        return None;
    }
    Some(SplitResult {
        tip_amount,
        total_bill,
        per_person,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loan_zero_interest_divides_evenly() {
        let r = calculate_loan(12_000.0, 0.0, 12).unwrap();
        assert!((r.monthly_emi - 1_000.0).abs() < 1e-6);
        assert!(r.total_interest.abs() < 1e-6);
    }

    #[test]
    fn loan_standard_emi_accuracy() {
        // $100,000 at 6% APR for 360 months -> ~$599.55
        let r = calculate_loan(100_000.0, 6.0, 360).unwrap();
        assert!((r.monthly_emi - 599.55).abs() < 0.05);
    }

    #[test]
    fn discount_and_tax_calculation() {
        let r = calculate_discount(200.0, 25.0, 10.0).unwrap();
        assert!((r.savings - 50.0).abs() < 1e-6);
        assert!((r.subtotal - 150.0).abs() < 1e-6);
        assert!((r.tax_amount - 15.0).abs() < 1e-6);
        assert!((r.final_price - 165.0).abs() < 1e-6);
    }

    #[test]
    fn tip_split_calculation() {
        let r = calculate_tip_split(100.0, 15.0, 4).unwrap();
        assert!((r.total_bill - 115.0).abs() < 1e-6);
        assert!((r.per_person - 28.75).abs() < 1e-6);
    }
    #[test]
    fn long_term_and_tiny_rate_are_numerically_stable() {
        let long = calculate_loan(100_000.0, 12.0, 100_000).unwrap();
        assert!((long.monthly_emi - 1_000.0).abs() < 1e-8);
        let tiny = calculate_loan(10_000.0, 1e-15, 10).unwrap();
        assert!((tiny.monthly_emi - 1_000.0).abs() < 1e-8);
    }
    #[test]
    fn rejects_nonfinite_derived_totals() {
        assert!(calculate_loan(f64::MAX, 12.0, 120).is_none());
        assert!(calculate_discount(f64::MAX, 0.0, 100.0).is_none());
        assert!(calculate_tip_split(f64::MAX, 100.0, 2).is_none());
    }
}
