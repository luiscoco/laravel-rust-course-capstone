pub(crate) trait Tutor {
    async fn answer(&self, question: &str) -> laravel::Result<String>;
}
pub struct DemoTutor;
impl Tutor for DemoTutor {
    async fn answer(&self, _: &str) -> laravel::Result<String> {
        Ok("A route maps a request to a handler.".into())
    }
}
