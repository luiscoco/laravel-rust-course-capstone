#[cfg(test)]
use crate::ai::lesson236::{DemoTutor, Tutor};
#[laravel::test]
async fn fake_tutor() -> laravel::Result<()> {
    let answer = DemoTutor.answer("What is routing?").await?;
    assert!(answer.contains("handler"));
    Ok(())
}
