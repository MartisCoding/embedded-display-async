use embedded_hal_async::delay::DelayNs;
use embedded_hal::digital::{ErrorType, OutputPin};
use crate::display::cmd::DisplayInterfaceExt;
use crate::display::{cmd, Display};
use crate::display::interface::{DisplayInterface, InterfacePixelFormat};
use crate::display::models::{Model, ModelInitError};
use crate::display::options::{ColorInversion, ColorOrder, ModelOptions, Orientation, RefreshOrder};




pub struct DisplayBuilder<DI, MODEL, RST>
where
    DI: DisplayInterface,
    MODEL: Model,
    MODEL::ColorFormat: InterfacePixelFormat<DI::Word>
{
    interface: DI,
    model: MODEL,
    rst: Option<RST>,
    options: ModelOptions,
}

impl<DI, MODEL> DisplayBuilder<DI, MODEL, NoRst> 
where
    DI: DisplayInterface,
    MODEL: Model,
    MODEL::ColorFormat: InterfacePixelFormat<DI::Word>,
{
    pub fn new(interface: DI, model: MODEL) -> Self {
        DisplayBuilder {
            interface,
            model,
            rst: None,
            options: ModelOptions::full_size::<MODEL>()
        }
    }
}

impl<DI, MODEL, RST> DisplayBuilder<DI, MODEL, RST> 
where
    DI: DisplayInterface,
    MODEL: Model,
    MODEL::ColorFormat: InterfacePixelFormat<DI::Word>,
    RST: OutputPin,
{
    pub async fn init(
        mut self,
        delay_source: &mut impl DelayNs,
    ) -> Result<Display<DI, MODEL, RST>, InitError<DI::Error, RST::Error>> {
        let to_u32 = |(a, b)| (u32::from(a), u32::from(b));
        let (width, height) = to_u32(self.options.display_size);
        let (offset_x, offset_y) = to_u32(self.options.display_offset);
        let (max_width, max_height) = to_u32(MODEL::FRAMEBUFFER_SIZE);
        
        if width == 0 || height == 0 || width > max_width || height > max_height {
            return Err(InitError::InvalidConfiguration(
                ConfigurationError::InvalidDisplaySize
            ));
        }
        if width + offset_x > max_width {
            return Err(InitError::InvalidConfiguration(
                ConfigurationError::InvalidDisplayOffset
            ));
        }
        if height + offset_y > max_height {
            return Err(InitError::InvalidConfiguration(
                ConfigurationError::InvalidDisplayOffset
            ));
        }
        
        match self.rst {
            Some(ref mut rst) => {
                rst.set_low().map_err(InitError::ResetPin)?;
                delay_source.delay_ms(MODEL::RESET_DURATION).await;
                rst.set_high().map_err(InitError::ResetPin)?;
            }
            None => self.interface.write_command(
                cmd::SoftReset
            ).await.map_err(InitError::Interface)?,
        }
        
        let madctl = self.model.init(
            &mut self.interface,
            delay_source,
            &self.options,
        ).await?;
        
        let display = Display {
            interface: self.interface,
            model: self.model,
            rst: self.rst,
            options: self.options,
            madctl,
            sleeping: false, 
        };
        Ok(display)
    }
    #[must_use]
    pub fn with_config<RST2: OutputPin>(
        mut self,
        config: BuilderConfig<RST2>,
    ) -> DisplayBuilder<DI, MODEL, RST2> {
        self.options.invert_colors = config.color_inversion;
        self.options.color_order = config.color_order;
        self.options.orientation = config.orientation;
        self.options.refresh_order = config.refresh_order;
        if config.display_size.is_some() {
            self.options.display_size = config.display_size.unwrap();
        }
        if config.display_offset.is_some() {
            self.options.display_offset = config.display_offset.unwrap();
        }
        DisplayBuilder {
            interface: self.interface,
            model: self.model,
            rst: config.rst,
            options: self.options,
        }
    }
}

pub struct BuilderConfig<RST>
where
    RST: OutputPin,
{
    pub rst: Option<RST>,
    pub color_inversion: ColorInversion,
    pub color_order: ColorOrder,
    pub orientation: Orientation,
    pub refresh_order: RefreshOrder,
    pub display_size: Option<(u16, u16)>,
    pub display_offset: Option<(u16, u16)>,
}

impl<RST> Default for BuilderConfig<RST>
where
    RST: OutputPin,
{
    fn default() -> Self {
        Self {
            rst: None,
            color_inversion: ColorInversion::default(),
            color_order: ColorOrder::default(),
            orientation: Orientation::default(),
            refresh_order: RefreshOrder::default(),
            display_size: None,
            display_offset: None,
        }
    }
}

#[derive(Debug)]
pub enum InitError<DI, P> {
    Interface(DI),
    ResetPin(P),
    InvalidConfiguration(ConfigurationError),
}

impl<DiError, P> From<ModelInitError<DiError>> for InitError<DiError, P> {
    fn from(e: ModelInitError<DiError>) -> Self {
        match e {
            ModelInitError::Interface(err) => Self::Interface(err),
            ModelInitError::InvalidConfiguration(cerr) => Self::InvalidConfiguration(cerr),
        }
    }
}

#[derive(Debug)]
pub enum ConfigurationError {
    UnsupportedInterface,
    InvalidDisplaySize,
    InvalidDisplayOffset,
}


struct NoRst;

impl OutputPin for NoRst {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl ErrorType for NoRst {
    type Error = core::convert::Infallible;
}
