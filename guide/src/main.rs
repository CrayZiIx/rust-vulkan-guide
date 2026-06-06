use ash::vk;

pub struct Engine {
    _entry: ash::Entry,
    pub instance: ash::Entry,
}

impl Engine {
    pub fn new() -> anyhow::Result<Self> {
        unsafe {
            todo!();
        }
    }

    pub fn destroy(self) -> anyhow::Result<()> {
        unsafe {
            Ok(())
        }
    }
}

fn main() -> anyhow::Result<()> {
    let engine = Engine::new()?;
    engine.destroy()?;

    Ok(())
}