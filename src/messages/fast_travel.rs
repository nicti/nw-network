//! The fast-travel landmark request's wire layout.
//!
//! `PlayerHousingComponentServerFacet_ClientRequestFastTravelTerritoryLandmark`
//! (type 3713) is 31 bytes in every captured body: the request id (two
//! u64s), a u16 landmark id, a u8 and the destination as a big-endian
//! `Vector3`. The client's sender (NewWorld+0x3599730) takes the landmark
//! id, the u8 and the destination as separate arguments. The schema had no
//! u8, so the destination was read one byte early and a byte was left over.

#[cfg(test)]
mod tests {
    use crate::generated_messages::PlayerHousingComponentServerFacetClientRequestFastTravelTerritoryLandmark as Request;
    use crate::serialize::{CARRIER_ENDIAN, Marshal, ReadBuffer, Unmarshal, WriteBuffer};

    /// A request in the captured layout, with made-up values: request id,
    /// landmark id 0x9c40, kind 0x16, destination (8000.5, 4100.25, 0.0).
    fn body() -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        out.extend_from_slice(&0x9c40u16.to_be_bytes());
        out.push(0x16);
        for v in [8000.5f32, 4100.25, 0.0] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        out
    }

    #[test]
    fn the_landmark_request_is_31_bytes() {
        assert_eq!(body().len(), 31);
    }

    #[test]
    fn the_landmark_request_reads_whole_and_roundtrips() {
        let bytes = body();
        let mut rb = ReadBuffer::new(CARRIER_ENDIAN, &bytes);
        let value = Request::unmarshal(&mut rb).expect("decodes");
        assert!(
            rb.remaining().is_empty(),
            "{} bytes unread",
            rb.remaining().len()
        );
        let mut wb = WriteBuffer::new(CARRIER_ENDIAN);
        value.marshal(&mut wb);
        assert_eq!(wb.into_vec(), bytes);
    }

    #[test]
    fn the_landmark_request_fields_land_where_the_client_writes_them() {
        let bytes = body();
        let mut rb = ReadBuffer::new(CARRIER_ENDIAN, &bytes);
        let v = Request::unmarshal(&mut rb).unwrap();
        assert_eq!(v.actor_request_id.target_local_id, 0x0102_0304_0506_0708);
        assert_eq!(v.actor_request_id.source_actor_ref, 0x090a_0b0c_0d0e_0f10);
        assert_eq!(v.landmark_id, 0x9c40);
        assert_eq!(v.travel_kind, 0x16);
        assert_eq!(
            (v.destination.x, v.destination.y, v.destination.z),
            (8000.5, 4100.25, 0.0)
        );
    }
}
