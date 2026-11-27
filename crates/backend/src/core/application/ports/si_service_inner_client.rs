pub trait SIServiceInnerClient: Send + Sync {
    fn refresh_authentication(&self);
}
