
pub trait Signal<T> {
    type Output;
    
    fn signal(self, value: T);
    async fn wait(&mut self) -> Self::Output;
}