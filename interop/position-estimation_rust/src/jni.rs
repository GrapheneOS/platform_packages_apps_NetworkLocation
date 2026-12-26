//! Documentation for jni module.

use jni::{
    bind_java_type, native_method,
    objects::{JObject, JObjectArray},
    Env, NativeMethod,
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

const _: NativeMethod = native_method! {
    java_type = app.grapheneos.networklocation.interop.position_estimation.PositionEstimation,
    type_map = {
        JMeasurement => app.grapheneos.networklocation.interop.position_estimation.Measurement,
        JPosition => app.grapheneos.networklocation.interop.position_estimation.Position,
    },
    extern fn estimate_position(measurements: JMeasurement[]) -> JPosition,
    fn = estimate_position_jni,
};

fn estimate_position_jni<'local>(
    env: &mut Env<'local>,
    _this: JObject<'local>,
    measurements: JObjectArray<'local, JMeasurement<'local>>,
) -> jni::errors::Result<JPosition<'local>> {
    logger::init(
        logger::Config::default()
            .with_tag_on_device("PositionEstimation")
            .with_max_level(LevelFilter::Info),
    );

    let len = measurements.len(env)?;
    debug!("number of measurements: {}", len);

    let mut converted = Vec::with_capacity(len);
    for index in 0..len {
        let m = measurements.get_element(env, index)?;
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
        return Ok(JPosition::null());
    };
    // kept from the previous version of the JNI binding to avoid dead_code error
    let _inliers_size = estimated.inliers_size;

    let p = estimated.position;
    let x = new_coordinate(env, &p.x)?;
    let y = new_coordinate(env, &p.y)?;
    let z = new_coordinate(env, &p.z)?;
    JPosition::new(env, &x, &y, &z)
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
