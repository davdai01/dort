use dort_core::{
    Result,
    context::HostContext,
    generated::{ConversionLocation, UpdateLocation, pending_conversion, pending_update},
    journal::{self, Diagnosis},
};

pub struct Status {
    pub transactions: Result<Vec<Diagnosis>>,
    pub update: Result<Option<UpdateLocation>>,
    pub conversion: Result<Option<ConversionLocation>>,
}

impl Status {
    pub fn read(host: &HostContext) -> Self {
        Self {
            transactions: journal::diagnose(host),
            update: pending_update(host),
            conversion: pending_conversion(host),
        }
    }

    pub fn blocks_writes(&self) -> bool {
        !matches!(self.update, Ok(None))
            || !matches!(self.conversion, Ok(None))
            || self
                .transactions
                .as_ref()
                .map_or(true, |rows| rows.iter().any(Diagnosis::blocks_writes))
    }
}
