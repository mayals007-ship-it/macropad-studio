use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("неизвестная клавиша: {0}")]
    UnknownKey(String),
    #[error("неизвестный модификатор: {0}")]
    UnknownModifier(String),
    #[error("неизвестная медиа-клавиша: {0}")]
    UnknownMedia(String),
    #[error("неизвестный контрол: {0}")]
    UnknownControl(String),
    #[error("недопустимый слой: {0}")]
    InvalidLayer(u8),
    #[error("слишком длинная последовательность: {0} (максимум 18)")]
    SequenceTooLong(usize),
    #[error("пустая последовательность")]
    EmptySequence,
    #[error("недопустимая задержка: {0} мс (максимум 6000)")]
    InvalidDelay(u16),
    #[error("недопустимый параметр: {0}")]
    Invalid(String),
}
