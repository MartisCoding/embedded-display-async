use embedded_hal_async::delay::DelayNs;
use super::cmd::{DisplayInterfaceExt, EnterNormalMode, ExitSleepMode, PixelFormat, SetAddressMode, SetDisplayOn, SetInvertMode, SetPixelFormat};
use super::super::interface::DisplayInterface;
use super::super::options::ModelOptions;

pub async fn init_common<DELAY, DI>(
    di: &mut DI,
    delay: &mut DELAY,
    options: &ModelOptions,
    pixel_format: PixelFormat,
) -> Result<SetAddressMode, DI::Error>
where
    DELAY: DelayNs,
    DI: DisplayInterface,
{
    let madctl = SetAddressMode::from(options);
    
    delay.delay_us(5_000).await;
    
    di.write_command(madctl).await?;
    di.write_raw(0x84, &[0x0]).await?;
    di.write_command(SetInvertMode::new(options.invert_colors)).await?;
    di.write_command(SetPixelFormat::new(pixel_format)).await?;
    
    di.write_command(EnterNormalMode).await?;
    
    delay.delay_us(120_000).await;
    
    di.write_command(ExitSleepMode).await?;
    
    delay.delay_us(140_000).await;
    
    di.write_command(SetDisplayOn).await?;
    
    Ok(madctl)
}