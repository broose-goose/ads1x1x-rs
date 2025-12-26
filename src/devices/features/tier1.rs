//! Features supported on all ADS1x1x devices.

use crate::{ic, Ads1x1x, BitFlags as BF, DataRate12Bit, DataRate16Bit, Error, Register};

impl<I2C, IC, CONV, MODE> Ads1x1x<I2C, IC, CONV, MODE> {
    #[inline]
    fn config_with_dr_bits(&self, dr2: bool, dr1: bool, dr0: bool) -> crate::Config {
        let cfg = self.config.clone();

        let cfg = if dr2 { cfg.with_high(BF::DR2) } else { cfg.with_low(BF::DR2) };
        let cfg = if dr1 { cfg.with_high(BF::DR1) } else { cfg.with_low(BF::DR1) };
        let cfg = if dr0 { cfg.with_high(BF::DR0) } else { cfg.with_low(BF::DR0) };

        cfg
    }
}

// -------- 12-bit mapping

#[inline]
fn dr_bits_12(rate: DataRate12Bit) -> (bool, bool, bool) {
    use crate::DataRate12Bit as DR;
    match rate {
        DR::Sps128 => (false, false, false),
        DR::Sps250 => (false, false, true),
        DR::Sps490 => (false, true, false),
        DR::Sps920 => (false, true, true),
        DR::Sps1600 => (true, false, false),
        DR::Sps2400 => (true, false, true),
        DR::Sps3300 => (true, true, false),
    }
}

// -------- 16-bit mapping

#[inline]
fn dr_bits_16(rate: DataRate16Bit) -> (bool, bool, bool) {
    use crate::DataRate16Bit as DR;
    match rate {
        DR::Sps8 => (false, false, false),
        DR::Sps16 => (false, false, true),
        DR::Sps32 => (false, true, false),
        DR::Sps64 => (false, true, true),
        DR::Sps128 => (true, false, false),
        DR::Sps250 => (true, false, true),
        DR::Sps475 => (true, true, false),
        DR::Sps860 => (true, true, true),
    }
}

// -------- sync implementations

impl<I2C, IC, MODE, E> Ads1x1x<I2C, IC, ic::Resolution12Bit, MODE>
where
    I2C: embedded_hal::i2c::I2c<Error = E>,
{
    /// Sets the data rate.
    pub fn set_data_rate(&mut self, rate: DataRate12Bit) -> Result<(), Error<E>> {
        let (dr2, dr1, dr0) = dr_bits_12(rate);
        let config = self.config_with_dr_bits(dr2, dr1, dr0);

        self.write_register(Register::CONFIG, config.bits)?;
        self.config = config;
        Ok(())
    }
}

impl<I2C, IC, MODE, E> Ads1x1x<I2C, IC, ic::Resolution16Bit, MODE>
where
    I2C: embedded_hal::i2c::I2c<Error = E>,
{
    /// Sets the data rate.
    pub fn set_data_rate(&mut self, rate: DataRate16Bit) -> Result<(), Error<E>> {
        let (dr2, dr1, dr0) = dr_bits_16(rate);
        let config = self.config_with_dr_bits(dr2, dr1, dr0);

        self.write_register(Register::CONFIG, config.bits)?;
        self.config = config;
        Ok(())
    }
}

// -------- async implementations

impl<I2C, IC, MODE, E> Ads1x1x<I2C, IC, ic::Resolution12Bit, MODE>
where
    I2C: embedded_hal_async::i2c::I2c<Error = E>,
{
    /// Sets the data rate.
    pub async fn set_data_rate_async(&mut self, rate: DataRate12Bit) -> Result<(), Error<E>> {
        let (dr2, dr1, dr0) = dr_bits_12(rate);
        let config = self.config_with_dr_bits(dr2, dr1, dr0);

        self.write_register_async(Register::CONFIG, config.bits).await?;
        self.config = config;
        Ok(())
    }
}

impl<I2C, IC, MODE, E> Ads1x1x<I2C, IC, ic::Resolution16Bit, MODE>
where
    I2C: embedded_hal_async::i2c::I2c<Error = E>,
{
    /// Sets the data rate.
    pub async fn set_data_rate_async(&mut self, rate: DataRate16Bit) -> Result<(), Error<E>> {
        let (dr2, dr1, dr0) = dr_bits_16(rate);
        let config = self.config_with_dr_bits(dr2, dr1, dr0);

        self.write_register_async(Register::CONFIG, config.bits).await?;
        self.config = config;
        Ok(())
    }
}
