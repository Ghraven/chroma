use chroma_config::assignment::assignment_policy::{
    AssignmentPolicy, RendezvousHashingAssignmentPolicy,
};
use chroma_memberlist::memberlist_provider::Member;
use chroma_types::{AttachedFunctionUuid, CollectionUuid};

pub struct WorkDistributor {
    assignment_policy: Box<dyn AssignmentPolicy>,
}

impl WorkDistributor {
    pub fn new(members: Vec<Member>) -> Self {
        let mut assignment_policy = Box::new(RendezvousHashingAssignmentPolicy::default());
        let member_ids: Vec<String> = members.iter().map(|m| m.member_id.clone()).collect();
        assignment_policy.set_members(member_ids);

        Self { assignment_policy }
    }

    pub fn is_my_work(
        &self,
        fn_id: &AttachedFunctionUuid,
        input_coll_id: &CollectionUuid,
        my_shard_id: &str,
    ) -> bool {
        let key = format!("{}-{}", fn_id, input_coll_id);

        // Use the same rendezvous hashing as compaction service
        match self.assignment_policy.assign_one(&key) {
            Ok(assigned_member) => assigned_member == my_shard_id,
            Err(_) => false,
        }
    }
}
