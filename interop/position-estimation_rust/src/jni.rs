//! Documentation for jni module.

use std::ptr::null_mut;

use jni::{
    bind_java_type,
    objects::{JClass, JObject, JObjectArray},
    sys::jobject,
    Env, EnvUnowned,
};
use log::{debug, LevelFilter};

use crate::{
    coordinate::Coordinate, estimate_position, measurement::Measurement, position::Position,
};

bind_java_type! {
    pub JCoordinate => app.grapheneos.networklocation.interop.position_estimation.Coordinate,
    constructors {
        fn new(real: jboolean, value: jdouble, six_sigma_squared: jdouble),
    },
    fields {
        real: jboolean,
        value: jdouble,
        six_sigma_squared: jdouble,
    },
}

bind_java_type! {
    pub JPosition => app.grapheneos.networklocation.interop.position_estimation.Position,
    type_map = {
        JCoordinate => app.grapheneos.networklocation.interop.position_estimation.Coordinate,
    },
    constructors {
        fn new(x: JCoordinate, y: JCoordinate, z: JCoordinate),
    },
    fields {
        non_null x: JCoordinate,
        non_null y: JCoordinate,
        non_null z: JCoordinate,
    },
}

bind_java_type! {
    pub JMeasurement => app.grapheneos.networklocation.interop.position_estimation.Measurement,
    type_map = {
        JPosition => app.grapheneos.networklocation.interop.position_estimation.Position,
    },
    fields {
        non_null position: JPosition,
        distance: jdouble,
        weight: jdouble,
    },
}

// SAFETY: There is no other global function of this name.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_grapheneos_networklocation_interop_position_1estimation_PositionEstimation_estimatePosition<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    measurements: JObjectArray<'local, JMeasurement<'local>>,
) -> jobject {
    unowned_env
        .with_env(|env| -> jni::errors::Result<jobject> {
            Ok(match estimate_position_jni(env, &measurements)? {
                Some(position) => JObject::from(position).into_raw(),
                None => null_mut(),
            })
        })
        .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

fn estimate_position_jni<'local>(
    env: &mut Env<'local>,
    measurements: &JObjectArray<'local, JMeasurement<'local>>,
) -> jni::errors::Result<Option<JPosition<'local>>> {
    logger::init(
        logger::Config::default()
            .with_tag_on_device("PositionEstimation")
            .with_max_level(LevelFilter::Info),
    );

    let len = env.get_array_length(measurements)? as usize;
    debug!("number of measurements: {}", len);

    let mut converted = Vec::with_capacity(len);
    for index in 0..len {
        let m = env.get_object_array_element(measurements, index)?;
        let pos = m.position(env)?;

        let x = pos.x(env)?;
        let y = pos.y(env)?;
        let z = pos.z(env)?;

        converted.push(Measurement {
            position: Position {
                x: read_coordinate(env, &x)?,
                y: read_coordinate(env, &y)?,
                z: read_coordinate(env, &z)?,
            },
            distance: m.distance(env)?,
            weight: m.weight(env)?,
        });
    }

    let Some(estimated) = estimate_position(&converted) else {
        return Ok(None);
    };
    // kept from the previous version of the JNI binding to avoid dead_code error
    let _inliers_size = estimated.inliers_size;

    let p = estimated.position;
    let x = new_coordinate(env, &p.x)?;
    let y = new_coordinate(env, &p.y)?;
    let z = new_coordinate(env, &p.z)?;
    Ok(Some(JPosition::new(env, &x, &y, &z)?))
}

fn read_coordinate(env: &mut Env, c: &JCoordinate) -> jni::errors::Result<Coordinate> {
    Ok(Coordinate {
        real: c.real(env)?,
        value: c.value(env)?,
        six_sigma_squared: c.six_sigma_squared(env)?,
    })
}

fn new_coordinate<'local>(
    env: &mut Env<'local>,
    c: &Coordinate,
) -> jni::errors::Result<JCoordinate<'local>> {
    JCoordinate::new(env, c.real, c.value, c.six_sigma_squared)
}
