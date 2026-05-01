use std::convert::Infallible;

use uf_ulog::EncodeError;
use uf_ulog::LogLevel;
use uf_ulog::MessageMeta;
use uf_ulog::Registry;
use uf_ulog::Topic;
use uf_ulog::TopicOf;
use uf_ulog::ULogCoreExporter;
use uf_ulog::ULogData;
use uf_ulog::ULogProducer;
use uf_ulog::ULogRegistry;

struct Acc {
    timestamp: u64,
    x: f32,
    y: f32,
    z: f32,
}

impl ULogData for Acc {
    const FORMAT: &'static str = "uint64_t timestamp;float x;float y;float z;";
    const NAME: &'static str = "accel_manual";
    const WIRE_SIZE: usize = 20;

    fn encode(&self, buf: &mut [u8]) -> Result<usize, EncodeError> {
        if buf.len() < Self::WIRE_SIZE {
            return Err(EncodeError::BufferOverflow);
        }

        buf[0..8].copy_from_slice(&self.timestamp.to_le_bytes());
        buf[8..12].copy_from_slice(&self.x.to_le_bytes());
        buf[12..16].copy_from_slice(&self.y.to_le_bytes());
        buf[16..20].copy_from_slice(&self.z.to_le_bytes());
        Ok(Self::WIRE_SIZE)
    }

    fn timestamp(&self) -> u64 {
        self.timestamp
    }
}

struct Gyro {
    timestamp: u64,
    x: f32,
    y: f32,
    z: f32,
}

impl ULogData for Gyro {
    const FORMAT: &'static str = "uint64_t timestamp;float x;float y;float z;";
    const NAME: &'static str = "gyro_manual";
    const WIRE_SIZE: usize = 20;

    fn encode(&self, buf: &mut [u8]) -> Result<usize, EncodeError> {
        if buf.len() < Self::WIRE_SIZE {
            return Err(EncodeError::BufferOverflow);
        }

        buf[0..8].copy_from_slice(&self.timestamp.to_le_bytes());
        buf[8..12].copy_from_slice(&self.x.to_le_bytes());
        buf[12..16].copy_from_slice(&self.y.to_le_bytes());
        buf[16..20].copy_from_slice(&self.z.to_le_bytes());
        Ok(Self::WIRE_SIZE)
    }

    fn timestamp(&self) -> u64 {
        self.timestamp
    }
}

enum ManualMessages {}

impl ULogRegistry for ManualMessages {
    const REGISTRY: Registry = Registry::new(&[
        MessageMeta {
            name: Gyro::NAME,
            format: Gyro::FORMAT,
            wire_size: Gyro::WIRE_SIZE,
        },
        MessageMeta {
            name: Acc::NAME,
            format: Acc::FORMAT,
            wire_size: Acc::WIRE_SIZE,
        },
    ]);
}

impl TopicOf<ManualMessages> for Gyro {
    const TOPIC: Topic<Self> = Topic::new(0);
}

impl TopicOf<ManualMessages> for Acc {
    const TOPIC: Topic<Self> = Topic::new(1);
}

#[derive(Default)]
struct PrintWriter;

impl embedded_io::ErrorType for PrintWriter {
    type Error = Infallible;
}

impl embedded_io::Write for PrintWriter {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        println!("{:?}", buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

fn main() {
    let timestamp = 1_772_079_727_637;
    let producer = ULogProducer::<ManualMessages>::new();
    let mut exporter = ULogCoreExporter::<_, ManualMessages>::new(PrintWriter)
        .start(timestamp)
        .unwrap();

    let gyro = Gyro {
        timestamp,
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    let acc = Acc {
        timestamp,
        x: 0.5,
        y: -0.5,
        z: 9.81,
    };

    exporter.accept(producer.data(&gyro).unwrap()).unwrap();
    exporter
        .accept(producer.data_instance(&acc, 1).unwrap())
        .unwrap();
    exporter
        .accept(producer.parameter_i32("SYS_LOGGER", 1).unwrap())
        .unwrap();
    exporter
        .accept(producer.log(LogLevel::Info, timestamp, "manual traits"))
        .unwrap();
    exporter.emit_sync().unwrap();

    println!("manual example completed without derive support");
}
