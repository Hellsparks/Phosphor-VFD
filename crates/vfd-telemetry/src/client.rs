//! gRPC client for the game's telemetry stream, with messages decoded at
//! runtime from the extracted schema.

use bytes::{Buf, BufMut};
use prost::Message;
use prost_reflect::{DescriptorPool, DynamicMessage, MessageDescriptor};
use tonic::codec::{Codec, DecodeBuf, Decoder, EncodeBuf, Encoder};
use tonic::Status;

use crate::schema::SERVICE;

/// Encodes and decodes [`DynamicMessage`]s of a known type.
pub struct DynCodec {
    pub response: MessageDescriptor,
}

pub struct DynEncoder;
pub struct DynDecoder(MessageDescriptor);

impl Encoder for DynEncoder {
    type Item = DynamicMessage;
    type Error = Status;
    fn encode(&mut self, item: DynamicMessage, dst: &mut EncodeBuf<'_>) -> Result<(), Status> {
        let bytes = item.encode_to_vec();
        dst.put_slice(&bytes);
        Ok(())
    }
}

impl Decoder for DynDecoder {
    type Item = DynamicMessage;
    type Error = Status;
    fn decode(&mut self, src: &mut DecodeBuf<'_>) -> Result<Option<DynamicMessage>, Status> {
        let bytes = src.copy_to_bytes(src.remaining());
        DynamicMessage::decode(self.0.clone(), bytes)
            .map(Some)
            .map_err(|e| Status::internal(format!("decode: {e}")))
    }
}

impl Codec for DynCodec {
    type Encode = DynamicMessage;
    type Decode = DynamicMessage;
    type Encoder = DynEncoder;
    type Decoder = DynDecoder;
    fn encoder(&mut self) -> DynEncoder {
        DynEncoder
    }
    fn decoder(&mut self) -> DynDecoder {
        DynDecoder(self.response.clone())
    }
}

/// Request and response types of the stream RPC.
pub fn stream_types(pool: &DescriptorPool) -> Option<(MessageDescriptor, MessageDescriptor)> {
    let svc = pool.get_service_by_name(SERVICE)?;
    let m = svc.methods().find(|m| m.name() == "TelemetryStream")?;
    Some((m.input(), m.output()))
}

pub type Frames = tonic::Streaming<DynamicMessage>;

/// Open the telemetry stream on `127.0.0.1:port`.
pub async fn open(pool: &DescriptorPool, port: u16) -> Result<Frames, String> {
    let (req, resp) = stream_types(pool).ok_or("schema has no TelemetryStream")?;
    let channel = tonic::transport::Endpoint::from_shared(format!("http://127.0.0.1:{port}"))
        .map_err(|e| e.to_string())?
        .connect_timeout(std::time::Duration::from_secs(2))
        .connect()
        .await
        .map_err(|e| e.to_string())?;
    let mut grpc = tonic::client::Grpc::new(channel);
    grpc.ready().await.map_err(|e| e.to_string())?;
    let path = tonic::codegen::http::uri::PathAndQuery::from_static(
        "/sc.game.telemetry.v1.GameTelemetryService/TelemetryStream",
    );
    let r = grpc
        .server_streaming(
            tonic::Request::new(DynamicMessage::new(req)),
            path,
            DynCodec { response: resp },
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(r.into_inner())
}
