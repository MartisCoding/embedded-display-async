mod surface;
mod util;
mod signal;


use embedded_hal::digital::OutputPin;
use heapless::Vec;
use crate::display::{Display, DisplayInterface, Model};
use crate::renderer::signal::Signal;
use crate::renderer::surface::{Surface, SID};

pub struct Renderer<'a, DI, MODEL, RST, SIG>
where
    DI: DisplayInterface,
    MODEL: Model,
    RST: OutputPin,
    SIG: Signal<()>,
{
    display: &'a mut Display<DI, MODEL, RST>,
    set: SurfaceSignalSet<SIG>
}

impl 


struct SurfaceSignalSet<SIG, const N: usize> 
where
    SIG: Signal<()>
{
    sids: Vec<SID, N>,
    surfaces: Vec<Surface, N>,
    signals: Vec<SIG, N>,
}