use super::{container_telemetry::ContainerTelemetry, pocketqube_telemetry::PocketQubeTelemetry};

// Quarter-second ticks. The clocks start at each payload's power-up.
pub const RELEASE: u32 = 27 * 4;
const CONTAINER_LANDING: u32 = 81 * 4;
pub const END: u32 = RELEASE + 534;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn tenth(x: f32) -> f32 {
    (10. * x).round() / 10.
}

// Same local reference for the two barometers (assumed ground elevation 700 m).
fn atmosphere(h: f32) -> (f32, f32) {
    let pressure = 101325. * (1. - (700. + h) / 44330.).powf(5.255);
    (pressure.round(), tenth(23. - 0.0065 * h))
}

// Constant boost for 3 s, coast for 11 s, then parachute braking to 10 m/s.
// Position and speed match at every join before touchdown.
fn height(t: f32) -> f32 {
    let peak_speed = 1200. / 14.;
    if t < 6. {
        0.
    } else if t < 9. {
        peak_speed * (t - 6.).powi(2) / 6.
    } else if t < 20. {
        600. - peak_speed * (20. - t).powi(2) / 22.
    } else if t < 22. {
        600. - 2.5 * (t - 20.).powi(2)
    } else {
        (810. - 10. * t).max(0.)
    }
}

pub fn container(tick: u32) -> Option<ContainerTelemetry> {
    let slow = RELEASE + 20;
    if tick > CONTAINER_LANDING || (tick > slow && tick % 4 != 0) {
        return None;
    }
    let t = tick as f32 / 4.;
    let mut c = super::create_default_container_telemetry();
    c.packet_count = 1 + tick.min(slow) + tick.saturating_sub(slow) / 4;
    c.mission_time = format!("{t:.3}");
    c.mode = "S".into();
    c.altitude = tenth(height(t));
    (c.pressure, c.temperature) = atmosphere(c.altitude);
    c.state = match tick {
        0..=23 => "LAUNCH_PAD",
        24..=79 => "ASCENT",
        80..=83 => "APOGEE",
        RELEASE => "PQ_RELEASE",
        CONTAINER_LANDING => "LANDED",
        _ => "DESCENT",
    }
    .into();
    c.mech_state = if tick >= RELEASE {
        "0x03"
    } else if tick >= RELEASE - 2 {
        "0x01"
    } else {
        "0x00"
    }
    .into();
    let servo = (-((t - 27.) / 0.55).powi(2)).exp();
    c.batt_i = (185. + 4. * (0.5 * t).sin() + 145. * servo - 22. * smooth(t - 32.)).round();
    c.batt_v = tenth(4.15 - 0.001 * t - 0.07 * servo);
    Some(c)
}

pub fn pocket(tick: u32) -> Option<PocketQubeTelemetry> {
    if !(RELEASE..=END).contains(&tick) {
        return None;
    }
    let age = tick - RELEASE;
    let t = age as f32 / 4.;
    let mut p = super::create_default_pocketqube_telemetry();
    p.packet_count = age + 1;
    p.mode = "S".into();
    p.mission_time = format!("{t:.3}");
    // Inherit the container's velocity and slow to 4 m/s over two seconds.
    let opening = t.min(2.);
    let altitude = tenth(540. - 4. * t - 6. * opening + 1.5 * opening * opening);
    let (pressure, temperature) = atmosphere(altitude);
    p.altitude = Some(altitude);
    p.pressure = Some(pressure);
    p.temperature = Some(temperature);
    let seconds = 27 + age / 4;
    p.gnss_time = format!("15:{:02}:{:02}", seconds / 60, seconds % 60);
    p.gnss_altitude = Some(tenth(700. + altitude + 0.6 * (0.2 * t).sin()));
    let north = 26. + 1.25 * t + 6. * (t * 0.1).sin();
    let east = 47. + 2.1 * t + 9. * (t * 0.07).sin();
    p.gnss_latitude = Some(-33.648272 + north as f64 / 111195.);
    p.gnss_longitude = Some(-65.420338 + east as f64 / 92570.);
    p.gnss_sats = Some(10 + (age / 200) as u8);
    let sway = (0.8 * t).sin();
    let tilt = (0.8 * t).cos();
    let yaw = 0.15 * t + 0.25 * (0.4 * t).sin();
    let motion = smooth((END - tick) as f32 / 4.);
    p.rot_rate_x = Some(tenth(5. * tilt * motion));
    p.rot_rate_y = Some(tenth(-5. * sway * motion));
    p.rot_rate_z = Some(tenth((0.15 + 0.1 * (0.4 * t).cos()).to_degrees() * motion));
    p.accel_x = Some(1.07 * tilt);
    p.accel_y = Some(-1.07 * sway);
    p.accel_z = Some(-9.75 - 3. * (1. - smooth((t - 1.75) / 0.5)));
    p.mag_x = Some((235. * yaw.cos()).round());
    p.mag_y = Some((-235. * yaw.sin()).round());
    p.mag_z = Some((165. + 7. * sway).round());
    let panels = smooth((t - 5.) / 1.5);
    p.solar_1 = Some((panels * (430. + 48. * yaw.cos())).round() / 100.);
    p.solar_2 = Some((panels * (430. - 48. * yaw.cos())).round() / 100.);
    p.mech_state = if t >= 5. { "0x03" } else { "0x00" }.into();
    let load = panels * (1. - panels) * 4.;
    p.current = Some((210. + 85. * load + 5. * sway).round());
    p.voltage = Some(tenth(4.15 - 0.0012 * t - 0.05 * load));
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_flight_is_continuous() {
        let mut last_c = super::super::create_default_container_telemetry();
        let mut last_p = super::super::create_default_pocketqube_telemetry();
        for tick in 0..=END {
            if let Some(c) = container(tick) {
                assert_eq!(c.packet_count, last_c.packet_count + 1);
                assert!((c.altitude - last_c.altitude).abs() < 22.);
                if tick > 0 {
                    assert!((c.altitude - last_c.altitude) * (c.pressure - last_c.pressure) <= 0.);
                }
                last_c = c;
            }
            if let Some(p) = pocket(tick) {
                assert_eq!(p.packet_count, last_p.packet_count + 1);
                if tick == RELEASE {
                    assert_eq!(p.altitude.unwrap(), 540.);
                    assert_eq!(last_c.altitude, p.altitude.unwrap());
                    assert_eq!(last_c.pressure, p.pressure.unwrap());
                } else {
                    assert!((0.9..=2.5).contains(&(last_p.altitude.unwrap() - p.altitude.unwrap())));
                    assert!(p.pressure.unwrap() > last_p.pressure.unwrap());
                    assert!((p.gnss_latitude.unwrap() - last_p.gnss_latitude.unwrap()).abs() < 0.00001);
                    assert!((p.gnss_longitude.unwrap() - last_p.gnss_longitude.unwrap()).abs() < 0.00001);
                }
                if tick < RELEASE + 20 {
                    assert_eq!(p.solar_1.unwrap(), 0.);
                }
                last_p = p;
            } else {
                assert!(tick < RELEASE);
            }
        }
        assert_eq!(last_c.packet_count, 178);
        assert_eq!(last_c.state, "LANDED");
        assert_eq!(last_p.packet_count, 535);
        assert_eq!((last_c.altitude, last_p.altitude.unwrap()), (0., 0.));
        assert_eq!(last_p.mech_state, "0x03");
    }
}
