use super::order::OrderStatus;

/// `refunded` sudah termasuk refund yang masih diproses.
pub fn check_refund(status: OrderStatus, paid: i64, refunded: i64, amount: i64) -> Result<(), String> {
    if status != OrderStatus::Paid {
        return Err("Hanya transaksi yang sudah dibayar yang bisa direfund.".into());
    }
    if amount <= 0 || amount > paid - refunded {
        return Err(format!("Nominal refund harus antara Rp1 dan Rp{}.", paid - refunded));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refund_tidak_boleh_melebihi_sisa() {
        assert!(check_refund(OrderStatus::Paid, 10_000, 4_000, 6_000).is_ok());
        assert!(check_refund(OrderStatus::Paid, 10_000, 4_000, 6_001).is_err());
        assert!(check_refund(OrderStatus::Paid, 10_000, 0, 0).is_err());
        assert!(check_refund(OrderStatus::Pending, 10_000, 0, 1).is_err());
    }
}
