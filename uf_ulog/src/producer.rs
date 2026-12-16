use core::marker::PhantomData;

use crate::{
    EncodeError, LogLevel, ParameterValue, Record, RecordMeta, TopicOf, ULogData, ULogRegistry,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    InvalidTopicIndex,
    InvalidMultiId,
    InvalidWireSize,
    Encode(EncodeError),
    RecordTooLarge,
    ParameterNameTooLong,
}

pub struct ULogProducer<
    R: ULogRegistry,
    const RECORD_CAP: usize = 128,
    const MAX_MULTI_IDS: usize = 4,
> {
    _messages: PhantomData<R>,
}

impl<R, const RECORD_CAP: usize, const MAX_MULTI_IDS: usize>
    ULogProducer<R, RECORD_CAP, MAX_MULTI_IDS>
where
    R: ULogRegistry,
{
    pub fn new() -> Self {
        Self {
            _messages: PhantomData,
        }
    }

    pub fn log(&self, level: LogLevel, ts: u64, msg: &str) -> Record<RECORD_CAP> {
        let text = truncate_utf8(msg, RECORD_CAP);
        Record::new_log(level, None, ts, text.as_bytes())
    }

    pub fn log_tagged(&self, level: LogLevel, tag: u16, ts: u64, msg: &str) -> Record<RECORD_CAP> {
        let text = truncate_utf8(msg, RECORD_CAP);
        Record::new_log(level, Some(tag), ts, text.as_bytes())
    }

    pub fn parameter_i32(&self, name: &str, value: i32) -> Result<Record<RECORD_CAP>, BuildError> {
        self.parameter("int32_t", name, ParameterValue::I32(value))
    }

    pub fn parameter_f32(&self, name: &str, value: f32) -> Result<Record<RECORD_CAP>, BuildError> {
        self.parameter("float", name, ParameterValue::F32(value))
    }

    pub fn data<T>(&self, value: &T) -> Result<Record<RECORD_CAP>, BuildError>
    where
        T: ULogData + TopicOf<R>,
    {
        self.data_instance(value, 0)
    }

    pub fn data_instance<T>(
        &self,
        value: &T,
        instance: u8,
    ) -> Result<Record<RECORD_CAP>, BuildError>
    where
        T: ULogData + TopicOf<R>,
    {
        let topic_index = <T as TopicOf<R>>::TOPIC.id();
        if usize::from(topic_index) >= R::REGISTRY.len() {
            return Err(BuildError::InvalidTopicIndex);
        }

        if usize::from(instance) >= MAX_MULTI_IDS {
            return Err(BuildError::InvalidMultiId);
        }

        if T::WIRE_SIZE > RECORD_CAP {
            return Err(BuildError::RecordTooLarge);
        }

        let mut bytes = heapless::Vec::<u8, RECORD_CAP>::new();
        bytes
            .resize_default(T::WIRE_SIZE)
            .map_err(|_| BuildError::RecordTooLarge)?;

        let encoded_len = value
            .encode(bytes.as_mut_slice())
            .map_err(BuildError::Encode)?;
        if encoded_len != T::WIRE_SIZE {
            return Err(BuildError::InvalidWireSize);
        }

        Ok(Record::from_parts(
            RecordMeta::Data {
                topic_index,
                instance,
            },
            bytes,
        ))
    }

    fn parameter(
        &self,
        ty: &str,
        name: &str,
        value: ParameterValue,
    ) -> Result<Record<RECORD_CAP>, BuildError> {
        let mut bytes = heapless::Vec::<u8, RECORD_CAP>::new();
        if bytes.extend_from_slice(ty.as_bytes()).is_err()
            || bytes.push(b' ').is_err()
            || bytes.extend_from_slice(name.as_bytes()).is_err()
            || bytes.len() > usize::from(u8::MAX)
        {
            return Err(BuildError::ParameterNameTooLong);
        }

        Ok(Record::from_parts(RecordMeta::Parameter { value }, bytes))
    }
}

impl<R, const RECORD_CAP: usize, const MAX_MULTI_IDS: usize> Default
    for ULogProducer<R, RECORD_CAP, MAX_MULTI_IDS>
where
    R: ULogRegistry,
{
    fn default() -> Self {
        Self::new()
    }
}

fn truncate_utf8(msg: &str, max_len: usize) -> &str {
    if msg.len() <= max_len {
        return msg;
    }
    let mut end = max_len;
    while end > 0 && !msg.is_char_boundary(end) {
        end -= 1;
    }
    &msg[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAP: usize = 16;
    const MI: usize = 8;

    struct SampleData;

    impl ULogData for SampleData {
        const FORMAT: &'static str = "uint64_t timestamp;";
        const NAME: &'static str = "sample";
        const WIRE_SIZE: usize = 8;

        fn encode(&self, buf: &mut [u8]) -> Result<usize, EncodeError> {
            if buf.len() < 8 {
                return Err(EncodeError::BufferOverflow);
            }
            buf[..8].copy_from_slice(&100u64.to_le_bytes());
            Ok(8)
        }

        fn timestamp(&self) -> u64 {
            100
        }
    }

    enum TestMessages {}

    impl crate::ULogRegistry for TestMessages {
        const REGISTRY: crate::Registry = crate::Registry::new(&[crate::MessageMeta {
            name: SampleData::NAME,
            format: SampleData::FORMAT,
            wire_size: SampleData::WIRE_SIZE,
        }]);
    }

    impl crate::TopicOf<TestMessages> for SampleData {
        const TOPIC: crate::Topic<Self> = crate::Topic::new(0);
    }

    #[test]
    fn build_log_record() {
        let producer = ULogProducer::<TestMessages, CAP, MI>::new();
        let record = producer.log(LogLevel::Info, 42, "boot");

        assert_eq!(record.kind(), crate::RecordKind::LoggedString);
    }

    #[test]
    fn rejects_too_large_instance() {
        let producer = ULogProducer::<TestMessages, CAP, 1>::new();
        let sample = SampleData;
        let status = producer.data_instance(&sample, 1);

        assert_eq!(status, Err(BuildError::InvalidMultiId));
    }

    #[test]
    fn writes_parameter() {
        let producer = ULogProducer::<TestMessages, CAP, MI>::new();
        let rec = producer.parameter_i32("P", 1).unwrap();

        assert_eq!(rec.kind(), crate::RecordKind::Parameter);
    }

    #[derive(Default)]
    struct BadSize;

    impl ULogData for BadSize {
        const FORMAT: &'static str = "uint64_t timestamp;";
        const NAME: &'static str = "bad_size";
        const WIRE_SIZE: usize = 8;

        fn encode(&self, buf: &mut [u8]) -> Result<usize, EncodeError> {
            if buf.len() < 8 {
                return Err(EncodeError::BufferOverflow);
            }
            buf[..4].copy_from_slice(&[1, 2, 3, 4]);
            Ok(4)
        }

        fn timestamp(&self) -> u64 {
            0
        }
    }

    enum MismatchMessages {}

    impl crate::ULogRegistry for MismatchMessages {
        const REGISTRY: crate::Registry = crate::Registry::new(&[crate::MessageMeta {
            name: BadSize::NAME,
            format: BadSize::FORMAT,
            wire_size: BadSize::WIRE_SIZE,
        }]);
    }

    impl crate::TopicOf<MismatchMessages> for BadSize {
        const TOPIC: crate::Topic<Self> = crate::Topic::new(0);
    }

    #[test]
    fn data_wire_size_mismatch_is_rejected() {
        let producer = ULogProducer::<MismatchMessages, CAP, MI>::new();
        let sample = BadSize;
        let status = producer.data_instance(&sample, 0);

        assert_eq!(status, Err(BuildError::InvalidWireSize));
    }

    enum TestMessagesDefault {}

    impl crate::ULogRegistry for TestMessagesDefault {
        const REGISTRY: crate::Registry = crate::Registry::new(&[crate::MessageMeta {
            name: SampleData::NAME,
            format: SampleData::FORMAT,
            wire_size: SampleData::WIRE_SIZE,
        }]);
    }

    impl crate::TopicOf<TestMessagesDefault> for SampleData {
        const TOPIC: crate::Topic<Self> = crate::Topic::new(0);
    }

    #[test]
    fn default_max_multi_ids_accepts_instance_three() {
        let producer = ULogProducer::<TestMessagesDefault, CAP>::new();
        let sample = SampleData;
        let status = producer.data_instance(&sample, 3);

        assert!(status.is_ok());
    }

    #[test]
    fn default_max_multi_ids_rejects_instance_four() {
        let producer = ULogProducer::<TestMessagesDefault, CAP>::new();
        let sample = SampleData;
        let status = producer.data_instance(&sample, 4);

        assert_eq!(status, Err(BuildError::InvalidMultiId));
    }

    #[test]
    fn log_truncates_utf8_on_char_boundary() {
        let producer = ULogProducer::<TestMessages, 3, MI>::new();
        // 'a' (1B) + U+20AC (3B) = 4B; cap 3 must truncate to "a" (1B), not split U+20AC
        let rec = producer.log(LogLevel::Info, 1, "a\u{20AC}b");
        assert_eq!(rec.bytes(), b"a");
        assert_eq!(core::str::from_utf8(rec.bytes()), Ok("a"));

        let exact = ULogProducer::<TestMessages, 4, MI>::new();
        let rec = exact.log_tagged(LogLevel::Info, 7, 2, "a\u{20AC}b");
        assert_eq!(core::str::from_utf8(rec.bytes()), Ok("a\u{20AC}"));

        // U+20000 is a 4-byte UTF-8 scalar; cap 2 must truncate to empty
        let tiny = ULogProducer::<TestMessages, 2, MI>::new();
        let rec = tiny.log(LogLevel::Info, 3, "\u{20000}");
        assert_eq!(rec.bytes(), b"");
    }

    #[test]
    fn data_encodes_payload_bytes_in_place() {
        let producer = ULogProducer::<TestMessages, CAP, MI>::new();
        let rec = producer.data(&SampleData).unwrap();
        assert_eq!(rec.bytes(), &100u64.to_le_bytes());
    }

    #[test]
    fn data_rejects_wire_size_exceeding_record_cap() {
        let producer = ULogProducer::<TestMessages, 4, MI>::new();
        let status = producer.data(&SampleData);
        assert_eq!(status, Err(BuildError::RecordTooLarge));
    }

    #[test]
    fn parameter_formats_type_and_name_directly() {
        let producer = ULogProducer::<TestMessages, CAP, MI>::new();
        let i_rec = producer.parameter_i32("GAIN", 7).unwrap();
        assert_eq!(i_rec.bytes(), b"int32_t GAIN");

        let f_rec = producer.parameter_f32("RATE", 1.5).unwrap();
        assert_eq!(f_rec.bytes(), b"float RATE");
    }
}
