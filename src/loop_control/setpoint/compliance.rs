pub struct ComplianceSetpoint {
    pub pressure: u16,
}

impl ComplianceSetpoint {
    /// Convert a raw 12-bit ADC count setpoint into a regulator pressure setpoint
    pub fn from_adc_counts(counts: u16) -> Self {
        ComplianceSetpoint { pressure: counts }
    }
}
