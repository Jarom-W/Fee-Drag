/// Inputs for an investment fee drag calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeeScenario {
    /// The initial investment balance.
    pub starting_balance: f64,
    /// The expected annual investment return as a decimal.
    pub annual_return: f64,
    /// The annual advisor fee rate as a decimal.
    pub advisor_fee_rate: f64,
    /// The annual fund expense ratio as a decimal.
    pub fund_expense_ratio: f64,
    /// The number of years to compound the investment.
    pub years: u32,
}

/// Results from an investment fee drag calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeeDragResult {
    /// Ending balance before advisor fees and fund expenses.
    pub gross_ending_balance: f64,
    /// Ending balance after advisor fees and fund expenses.
    pub net_ending_balance: f64,
    /// Difference between the gross and net ending balances.
    pub fee_drag: f64,
}

/// Calculates long-term fee drag for an investment scenario.
pub fn calculate_fee_drag(scenario: FeeScenario) -> FeeDragResult {
    let gross_ending_balance =
        scenario.starting_balance * (1.0 + scenario.annual_return).powi(scenario.years as i32);
    let net_return =
        scenario.annual_return - scenario.advisor_fee_rate - scenario.fund_expense_ratio;
    let net_ending_balance =
        scenario.starting_balance * (1.0 + net_return).powi(scenario.years as i32);

    FeeDragResult {
        gross_ending_balance,
        net_ending_balance,
        fee_drag: gross_ending_balance - net_ending_balance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        let difference = (actual - expected).abs();
        assert!(
            difference < 0.000_001,
            "expected {expected}, got {actual}, difference {difference}"
        );
    }

    #[test]
    fn calculates_fee_drag_for_one_year() {
        let scenario = FeeScenario {
            starting_balance: 1_000.0,
            annual_return: 0.10,
            advisor_fee_rate: 0.01,
            fund_expense_ratio: 0.02,
            years: 1,
        };

        let result = calculate_fee_drag(scenario);

        assert_close(result.gross_ending_balance, 1_100.0);
        assert_close(result.net_ending_balance, 1_070.0);
        assert_close(result.fee_drag, 30.0);
    }

    #[test]
    fn calculates_fee_drag_for_ten_years() {
        let scenario = FeeScenario {
            starting_balance: 10_000.0,
            annual_return: 0.07,
            advisor_fee_rate: 0.01,
            fund_expense_ratio: 0.005,
            years: 10,
        };

        let result = calculate_fee_drag(scenario);
        let expected_gross = 10_000.0 * f64::powi(1.07, 10);
        let expected_net = 10_000.0 * f64::powi(1.055, 10);

        assert_close(result.gross_ending_balance, expected_gross);
        assert_close(result.net_ending_balance, expected_net);
        assert_close(result.fee_drag, expected_gross - expected_net);
    }
}
