use murmur3::murmur3_x64_128;
use std::{collections::HashMap, io::Cursor};

// Exact merge_hashes function from Chroma codebase
fn merge_hashes(x: u64, y: u64) -> u64 {
    let mut acc = x ^ y;
    acc ^= acc >> 33;
    acc = acc.wrapping_mul(0xFF51AFD7ED558CCD);
    acc ^= acc >> 33;
    acc = acc.wrapping_mul(0xC4CEB9FE1A85EC53);
    acc ^= acc >> 33;
    acc
}

fn calculate_assignment(collection_id: &str) -> String {
    let members = vec![
        "compaction-service-0",
        "compaction-service-1",
        "compaction-service-2",
        "compaction-service-3",
        "compaction-service-4",
        "compaction-service-5",
        "compaction-service-6",
        "compaction-service-7",
        "compaction-service-8",
        "compaction-service-9",
        "compaction-service-10",
        "compaction-service-11",
    ];

    let mut best_member = String::new();
    let mut highest_hash = 0u64;

    // println!("Calculating assignment for collection: {}", collection_id);
    // println!("Member assignments:");

    for member in members {
        // Calculate hashes using the exact same logic as Murmur3Hasher in Chroma
        let member_hash_result = murmur3_x64_128(&mut Cursor::new(member), 0);
        let key_hash_result = murmur3_x64_128(&mut Cursor::new(collection_id), 0);

        match (member_hash_result, key_hash_result) {
            (Ok(member_hash), Ok(key_hash)) => {
                let member_hash_64 = member_hash as u64;
                let key_hash_64 = key_hash as u64;
                let merged_hash = merge_hashes(member_hash_64, key_hash_64);

                // println!("  {}: hash = {}", member, merged_hash);

                if merged_hash > highest_hash {
                    highest_hash = merged_hash;
                    best_member = member.to_string();
                }
            }
            _ => {
                println!("  {}: hash calculation failed", member);
            }
        }
    }

    // println!("\nWinner: {} with hash {}", best_member, highest_hash);
    best_member
}

fn main() {
    let collection_ids = [
        "08f4ecfd-3e0d-42a4-a8d6-ee2f196b6770",
        "098797da-2362-432f-b67b-fdd469c038b9",
        "0aa39b5a-993e-4a01-b046-b4be4b4c662b",
        "0cd0ac63-03e7-40e0-b35d-9ceb940591ee",
        "0f0c1cec-03d6-4cc4-81e4-3137adbbc11e",
        "145a9bbd-fbac-4614-be3b-1f739ef0d6ce",
        "16d717e7-5c07-44c9-99f5-b7a9ed0a0c0b",
        "16f54eb0-c28c-4ddd-87a0-f21410d8098c",
        "1813a422-bbbd-4df1-aef3-f5dc97787fe6",
        "1df60708-c841-4fdd-b5fa-13de077b753c",
        "1f372b4b-35d2-40ae-a68b-3187854b78b8",
        "214bb921-f5ec-4a99-84e1-332c441939a0",
        "2350033d-237d-4dcc-8876-7fe8b58dd2f7",
        "241f5aab-cb6f-4720-9028-0dc8f361f8ea",
        "27fe7762-7c64-4f04-a937-d92263d052f3",
        "2a8dec6b-52c6-492b-a581-b278dbe8e483",
        "2abee407-2854-4262-a740-0ce2764bd628",
        "2c8b29a6-240c-4fd3-bf02-fa0adeb99019",
        "3037f327-34c0-46dd-bcb4-12ea02ff51dc",
        "37df9f28-d8b9-4942-b2e2-af0bdcf268f5",
        "3b9288f6-d04b-493a-a1c4-c106c2891475",
        "3f83fd94-37f3-40c2-9dd0-4eb2d71bf850",
        "407b993d-0b79-464b-9aab-5cb3cdbfd54f",
        "50c25ae6-216c-4136-ba6b-5536b4e7cc02",
        "542614e2-e8ac-4d40-b792-45978c3cfb21",
        "5977917a-5934-46f0-8267-1cfb49e5f632",
        "5d21499e-7347-4108-a5b6-0bf597fd945d",
        "63fed594-5ea8-47e9-bcb0-720f09aa1f16",
        "676e2b61-df8b-4226-9452-3964f4d887a7",
        "6c571ecf-a837-41b4-bdb1-314243186526",
        "6ffd90dc-093e-466e-b8d1-97202d25d3ff",
        "7334df3e-fbf1-4c18-ab44-78edcc29a2a0",
        "752ad6fb-fcf4-4e08-8f2c-eb63b9b754b9",
        "7c0c21df-fe0f-48d7-9c67-b3801f0f8509",
        "7d094b4f-1c2b-4bfa-aa7c-f87020b73bbb",
        "88ddd895-763f-4e7b-8992-35e64bf9da28",
        "8a5f93c1-a691-4893-b0b3-dad767d8e8bd",
        "8b1bd03c-1f95-4901-a911-a7ab79c8f460",
        "92329b9f-64cb-47db-a978-05a50a6ea75b",
        "a1e9e445-7ad4-4872-9920-f0d56e8f261f",
        "a546199a-98b8-424d-ab1e-c3fdbc39b04f",
        "a5b7fe28-6419-440e-8d3a-a0cd4c8cd49e",
        "b14cac28-3bcd-4c33-aa06-2899f25772cb",
        "b4736a35-efe3-489c-b010-70527e6285e5",
        "b99b7d53-87e1-4971-8623-2bb78a686af4",
        "c15bc8a9-a55e-4f1c-bada-abc502b0a062",
        "c64dc46e-ed91-46e2-b4cf-6b036b87f387",
        "cb4d7800-b322-4e1c-9252-4819a5d2c7f9",
        "d077f9e9-19af-4f10-ae13-0d57c7e176da",
        "d23f4db4-15e8-43df-8c1c-954f34a2f28d",
        "d3311764-1bb8-4a62-9a4a-fa8977468f2c",
        "d57a7ce5-ae36-4b6b-8816-ea9c1bacc73f",
        "dedf2bad-bdef-4525-be0a-1eb4430507ab",
        "e3bf73fe-d9b1-4f1d-b49a-5186356c0803",
        "e84f8357-e56a-4feb-ace6-e1467adb87b9",
        "efa2b1ed-f7e8-4377-86a3-069c7c0f871e",
        "f12638e6-c299-4f4f-b66c-f95fc535675a",
        "f5191cb4-9a03-4338-9912-ef2dfc75e245",
        "f85417c0-4096-4248-82be-c067fd03f479",
        "fa9a18bd-5faf-441b-a6cd-cb4120633051",
        "fad88669-f26d-401d-9522-f7486f328ff4",
        "fb12da6e-70ae-40cb-a50f-3b16198515d0",
        "fb2987ac-c086-47be-915c-eaaac049c9a2",
        "fc877ba4-e275-4db3-a84e-b2c2b28366f8",
    ];
    let mut map = HashMap::new();
    for collection_id in collection_ids {
        let assigned_member = calculate_assignment(collection_id);
        // add one to the count for this member
        map.entry(assigned_member.clone())
            .and_modify(|count| *count += 1)
            .or_insert(1);
        println!(
            "Collection {} should be assigned to: {}",
            collection_id, assigned_member
        );
    }
    println!("{:?}", map);
}
