use chroma_error::{ChromaError, ErrorCodes};
use chroma_types::chroma_proto::{
    work_queue_service_client::WorkQueueServiceClient, FinishWorkRequest, GetWorkRequest,
    GetWorkResponse, PushWorkRequest,
};
use tonic::Request;

#[derive(Debug, Clone)]
pub struct WorkQueueClient {
    client: WorkQueueServiceClient<tonic::transport::Channel>,
}

impl WorkQueueClient {
    pub async fn new(endpoint: String) -> Result<Self, Box<dyn ChromaError>> {
        let client = WorkQueueServiceClient::connect(endpoint).await.map_err(
            |e: tonic::transport::Error| {
                let err: Box<dyn ChromaError> =
                    Box::new(WorkQueueClientError::ConnectionError(e.to_string()));
                err
            },
        )?;

        Ok(Self { client })
    }

    pub async fn push_work(
        &mut self,
        fn_id: String,
        input_coll_id: String,
        completion_offset: i64,
    ) -> Result<(), Box<dyn ChromaError>> {
        let request = Request::new(PushWorkRequest {
            fn_id,
            input_coll_id,
            completion_offset,
        });

        self.client
            .push_work(request)
            .await
            .map_err(|e: tonic::Status| {
                let err: Box<dyn ChromaError> =
                    Box::new(WorkQueueClientError::RequestError(e.to_string()));
                err
            })?;

        Ok(())
    }

    pub async fn finish_work(
        &mut self,
        fn_id: String,
        input_coll_id: String,
        completion_offset: i64,
    ) -> Result<(), Box<dyn ChromaError>> {
        let request = Request::new(FinishWorkRequest {
            fn_id,
            input_coll_id,
            completion_offset,
        });

        self.client
            .finish_work(request)
            .await
            .map_err(|e: tonic::Status| {
                let err: Box<dyn ChromaError> =
                    Box::new(WorkQueueClientError::RequestError(e.to_string()));
                err
            })?;

        Ok(())
    }

    pub async fn get_work(
        &mut self,
        shard_id: String,
        limit: u32,
    ) -> Result<GetWorkResponse, Box<dyn ChromaError>> {
        let request = Request::new(GetWorkRequest { shard_id, limit });

        let response = self
            .client
            .get_work(request)
            .await
            .map_err(|e: tonic::Status| {
                let err: Box<dyn ChromaError> =
                    Box::new(WorkQueueClientError::RequestError(e.to_string()));
                err
            })?;

        Ok(response.into_inner())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum WorkQueueClientError {
    #[error("Failed to connect: {0}")]
    ConnectionError(String),

    #[error("Request failed: {0}")]
    RequestError(String),
}

impl ChromaError for WorkQueueClientError {
    fn code(&self) -> ErrorCodes {
        match self {
            WorkQueueClientError::ConnectionError(_) => ErrorCodes::Unavailable,
            WorkQueueClientError::RequestError(_) => ErrorCodes::Internal,
        }
    }
}
