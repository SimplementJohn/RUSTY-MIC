//! Which microphones, headphones and cable this computer has.

use wasapi::{DeviceEnumerator, Direction};

use crate::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// Stays the same when the device is renamed or plugged in again at the same place.
    pub id: String,
    /// As Windows shows it: "Microphone (Studio One)".
    pub name: String,
    /// Of the hardware alone: "Studio One".
    pub hardware: String,
}

/// Both ends of VB-CABLE: what goes into `input` comes out of `output`, which other programs see as a microphone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cable {
    pub input: Device,
    pub output: Device,
}

/// Of the hardware, whatever its two ends are called.
const CABLE: &str = "VB-Audio Virtual Cable";

/// Runs with COM on this thread. A thread that uses it in another way works too.
pub(crate) fn with_com<T>(run: impl FnOnce() -> T) -> T {
    let _com = windows_core::init_mta();
    run()
}

fn all(direction: Direction) -> Result<Vec<Device>, Error> {
    let devices = DeviceEnumerator::new()?.get_device_collection(direction)?;
    let mut found = vec![];
    for device in &devices {
        // One that goes away meanwhile, or that has no name.
        let Ok(device) = device else { continue };
        let (Ok(id), Ok(name)) = (device.get_id(), device.get_friendlyname()) else {
            continue;
        };
        let hardware = device.get_interface_friendlyname().unwrap_or_else(|_| name.clone());
        found.push(Device {
            id,
            name: name.trim().to_owned(),
            hardware: hardware.trim().to_owned(),
        });
    }
    Ok(found)
}

/// The one Windows uses comes first. Without the cable: it would hear itself.
pub fn microphones() -> Result<Vec<Device>, Error> {
    with_com(|| {
        let mut devices = without_cable(all(Direction::Capture)?);
        let usual = DeviceEnumerator::new()?.get_default_device(Direction::Capture);
        if let Some(id) = usual.ok().and_then(|device| device.get_id().ok()) {
            // The others keep their order.
            devices.sort_by_key(|device| device.id != id);
        }
        Ok(devices)
    })
}

pub fn speakers() -> Result<Vec<Device>, Error> {
    with_com(|| Ok(without_cable(all(Direction::Render)?)))
}

/// `None` when VB-CABLE is not installed.
pub fn cable() -> Result<Option<Cable>, Error> {
    with_com(|| Ok(find_cable(all(Direction::Render)?, all(Direction::Capture)?)))
}

fn without_cable(devices: Vec<Device>) -> Vec<Device> {
    devices.into_iter().filter(|device| device.hardware != CABLE).collect()
}

fn find_cable(inputs: Vec<Device>, outputs: Vec<Device>) -> Option<Cable> {
    let is_cable = |device: &Device| device.hardware == CABLE;
    // Newer drivers have a second input, with 16 channels.
    let (many, few): (Vec<_>, Vec<_>) = inputs
        .into_iter()
        .filter(is_cable)
        .partition(|device| device.name.contains("16"));
    Some(Cable {
        input: few.into_iter().chain(many).next()?,
        output: outputs.into_iter().find(is_cable)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(name: &str, hardware: &str) -> Device {
        Device {
            id: name.to_owned(),
            name: name.to_owned(),
            hardware: hardware.to_owned(),
        }
    }

    #[test]
    fn the_cable_is_found_under_any_name() {
        let inputs = vec![
            device("Speakers (Realtek)", "Realtek"),
            device("CABLE In 16ch (VB-Audio Virtual Cable)", CABLE),
            device("CABLE Input (VB-Audio Virtual Cable)", CABLE),
        ];
        let outputs = vec![
            device("Microphone (Studio One)", "Studio One"),
            device("Rusty Studio One (VB-Audio Virtual Cable)", CABLE),
        ];
        let cable = find_cable(inputs.clone(), outputs.clone()).unwrap();
        assert_eq!(cable.input, inputs[2]);
        assert_eq!(cable.output, outputs[1]);
        assert_eq!(without_cable(outputs.clone()), outputs[..1]);
        assert_eq!(find_cable(inputs, outputs[..1].to_vec()), None);
    }
}
