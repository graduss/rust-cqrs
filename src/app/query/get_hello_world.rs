use std::future::Future;

pub trait Repository {
  fn get_hello_world(&self) -> impl Future<Output = String> + Send;
}

pub struct GetHelloWorld<R>
where
    R: Repository,
{
    repository: R,
}

impl<R> GetHelloWorld<R>
where
    R: Repository,
{
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self) -> String {
        self.repository.get_hello_world().await
    }
}
#[derive(Default)]
pub struct InMemoryRepository;
impl Repository for InMemoryRepository {
    fn get_hello_world(&self) -> impl Future<Output = String> + Send {
        async { "Hello, world!".to_string() }
    }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn test_get_hello_world() {
    // Given
    let repository = InMemoryRepository::default();
    let use_case = GetHelloWorld::new(repository);

    // When
    let result = use_case.execute().await;

    // Then
    assert_eq!(result, "Hello, world!");
  }
}

