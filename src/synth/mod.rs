//! Offline synthesis. The driver owns file access and publication.
mod gate;
mod lock;
mod propose;
#[cfg(test)]
mod tests;
