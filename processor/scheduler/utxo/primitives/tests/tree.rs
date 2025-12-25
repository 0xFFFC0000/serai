use borsh::{BorshSerialize, BorshDeserialize};
use rand_core::{OsRng, RngCore};

use serai_primitives::{ExternalAddress, ExternalBalance, Amount, ExternalCoin};
use primitives::Payment;

use serai_processor_utxo_scheduler_primitives::TreeTransaction;

/// A test address wrapper implementing the required traits.
#[derive(Clone, BorshSerialize, BorshDeserialize, Debug, PartialEq, Eq)]
struct TestAddress(ExternalAddress);

impl From<TestAddress> for ExternalAddress {
  fn from(t: TestAddress) -> Self {
    t.0
  }
}

impl TryFrom<ExternalAddress> for TestAddress {
  type Error = ();
  fn try_from(a: ExternalAddress) -> Result<Self, Self::Error> {
    Ok(TestAddress(a))
  }
}

/// Helper to generate a random TestAddress using OsRng.
fn random_address() -> TestAddress {
  let mut rng = OsRng;
  let len = (rng.next_u32() % 64 + 1) as usize;
  let mut bytes = vec![0u8; len];
  rng.fill_bytes(&mut bytes);
  TestAddress(ExternalAddress::new(bytes).unwrap())
}

/// Helper to generate a random Payment using OsRng.
fn random_payment(coin: ExternalCoin) -> Payment<TestAddress> {
  let mut rng = OsRng;
  let addr = random_address();
  let amount = Amount((rng.next_u64() % 1_000_000) + 1_000);
  let balance = ExternalBalance { coin, amount };
  Payment::new(addr, balance)
}

#[test]
fn test_tree_leaves_serialization_roundtrip() {
  let mut rng = OsRng;

  // Build a random set of payments
  let n = (rng.next_u32() % 8 + 1) as usize;
  let mut payments = Vec::with_capacity(n);
  for _ in 0..n {
    payments.push(random_payment(ExternalCoin::Bitcoin));
  }

  let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();

  // Test Leaves serialization roundtrip
  let leaf = TreeTransaction::<TestAddress>::Leaves { payments: payments.clone(), value };
  let serialized = borsh::to_vec(&leaf).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");
  let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

  // Assert binary equality
  assert_eq!(serialized, reserialized, "Serialization roundtrip failed for Leaves");

  // Assert structural equality
  match deserialized {
    TreeTransaction::Leaves {
      payments: deser_payments,
      value: deser_value,
    } => {
      assert_eq!(deser_value, value, "Value mismatch");
      assert_eq!(deser_payments.len(), payments.len(), "Payment count mismatch");
    }
    _ => panic!("Expected Leaves variant"),
  }
}

#[test]
fn test_tree_branch_serialization_roundtrip() {
  let mut rng = OsRng;

  // Create leaf nodes
  let n_leaves = (rng.next_u32() % 4 + 1) as usize;
  let mut leaves = Vec::with_capacity(n_leaves);
  for _ in 0..n_leaves {
    let n_payments = (rng.next_u32() % 4 + 1) as usize;
    let mut payments = Vec::with_capacity(n_payments);
    for _ in 0..n_payments {
      payments.push(random_payment(ExternalCoin::Ether));
    }
    let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
    leaves.push(TreeTransaction::<TestAddress>::Leaves { payments, value });
  }

  let branch_value = leaves.iter().map(|l| l.value()).sum::<u64>();

  // Test Branch serialization roundtrip
  let branch = TreeTransaction::<TestAddress>::Branch {
    children: leaves.clone(),
    value: branch_value,
  };

  let serialized = borsh::to_vec(&branch).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");
  let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

  // Assert binary equality
  assert_eq!(serialized, reserialized, "Serialization roundtrip failed for Branch");

  // Assert structural equality
  match deserialized {
    TreeTransaction::Branch {
      children: deser_children,
      value: deser_value,
    } => {
      assert_eq!(deser_value, branch_value, "Value mismatch");
      assert_eq!(deser_children.len(), leaves.len(), "Children count mismatch");
    }
    _ => panic!("Expected Branch variant"),
  }
}

#[test]
fn test_tree_nested_branch_serialization() {
  let mut rng = OsRng;

  // Create deeply nested structure: Branch -> [Leaves, Branch -> [Leaves, Leaves]]
  let mut inner_leaves_1 = Vec::new();
  for _ in 0..2 {
    let mut payments = Vec::new();
    for _ in 0..2 {
      payments.push(random_payment(ExternalCoin::Monero));
    }
    let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
    inner_leaves_1.push(TreeTransaction::<TestAddress>::Leaves { payments, value });
  }

  let inner_branch_value = inner_leaves_1.iter().map(|l| l.value()).sum::<u64>();
  let inner_branch = TreeTransaction::<TestAddress>::Branch {
    children: inner_leaves_1,
    value: inner_branch_value,
  };

  let mut outer_leaves = Vec::new();
  for _ in 0..1 {
    let mut payments = Vec::new();
    for _ in 0..3 {
      payments.push(random_payment(ExternalCoin::Bitcoin));
    }
    let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
    outer_leaves.push(TreeTransaction::<TestAddress>::Leaves { payments, value });
  }

  let outer_value = outer_leaves.iter().map(|l| l.value()).sum::<u64>() + inner_branch_value;
  let mut outer_children = outer_leaves;
  outer_children.push(inner_branch);

  let outer_branch = TreeTransaction::<TestAddress>::Branch {
    children: outer_children,
    value: outer_value,
  };

  let serialized = borsh::to_vec(&outer_branch).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");
  let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

  assert_eq!(serialized, reserialized, "Nested structure serialization roundtrip failed");
}

#[test]
fn test_tree_with_multiple_coins() {
  let coins = [
    ExternalCoin::Bitcoin,
    ExternalCoin::Ether,
    ExternalCoin::Dai,
    ExternalCoin::Monero,
  ];

  for coin in coins.iter() {
    let mut rng = OsRng;
    let n_payments = (rng.next_u32() % 8 + 1) as usize;
    let mut payments = Vec::with_capacity(n_payments);

    for _ in 0..n_payments {
      payments.push(random_payment(*coin));
    }

    let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
    let tree = TreeTransaction::<TestAddress>::Leaves { payments, value };

    let serialized = borsh::to_vec(&tree).expect("Serialization failed");
    let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
      .expect("Deserialization failed");
    let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

    assert_eq!(
      serialized, reserialized,
      "Serialization roundtrip failed for coin: {:?}",
      coin
    );
  }
}

#[test]
fn test_tree_single_payment() {
  // Edge case: single payment
  let payment = random_payment(ExternalCoin::Bitcoin);
  let value = payment.balance().amount.0;
  let tree = TreeTransaction::<TestAddress>::Leaves {
    payments: vec![payment],
    value,
  };

  let serialized = borsh::to_vec(&tree).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");
  let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

  assert_eq!(serialized, reserialized, "Single payment serialization roundtrip failed");
}

#[test]
fn test_tree_large_payments_set() {
  // Edge case: large number of payments
  let mut rng = OsRng;
  let n_payments = 256;
  let mut payments = Vec::with_capacity(n_payments);

  for _ in 0..n_payments {
    payments.push(random_payment(ExternalCoin::Ether));
  }

  let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
  let tree = TreeTransaction::<TestAddress>::Leaves { payments, value };

  let serialized = borsh::to_vec(&tree).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");
  let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

  assert_eq!(serialized, reserialized, "Large payments set serialization roundtrip failed");
}

#[test]
fn test_tree_children_method() {
  // Test the children() method for Leaves
  let mut payments = Vec::new();
  for _ in 0..5 {
    payments.push(random_payment(ExternalCoin::Bitcoin));
  }
  let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
  let leaf = TreeTransaction::<TestAddress>::Leaves {
    payments: payments.clone(),
    value,
  };

  assert_eq!(leaf.children(), 5, "Leaves should have 5 children (payments)");

  // Test the children() method for Branch
  let leaves = vec![leaf.clone(), leaf.clone(), leaf];
  let branch_value = leaves.iter().map(|l| l.value()).sum::<u64>();
  let branch = TreeTransaction::<TestAddress>::Branch {
    children: leaves,
    value: branch_value,
  };

  assert_eq!(branch.children(), 3, "Branch should have 3 children");
}

#[test]
fn test_tree_value_method() {
  // Test the value() method for Leaves
  let mut payments = Vec::new();
  let mut total = 0u64;
  for _ in 0..3 {
    let payment = random_payment(ExternalCoin::Dai);
    total += payment.balance().amount.0;
    payments.push(payment);
  }

  let leaf = TreeTransaction::<TestAddress>::Leaves {
    payments,
    value: total,
  };

  assert_eq!(leaf.value(), total, "Leaves value should match sum of payments");

  // Test the value() method for Branch
  let branch_total = 5000u64;
  let branch = TreeTransaction::<TestAddress>::Branch {
    children: vec![leaf],
    value: branch_total,
  };

  assert_eq!(branch.value(), branch_total, "Branch value should match stored value");
}

#[test]
fn test_tree_structural_equality_after_deserialization() {
  let mut rng = OsRng;
  let n_payments = (rng.next_u32() % 8 + 1) as usize;
  let mut payments = Vec::with_capacity(n_payments);

  for _ in 0..n_payments {
    payments.push(random_payment(ExternalCoin::Monero));
  }

  let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
  let original = TreeTransaction::<TestAddress>::Leaves {
    payments: payments.clone(),
    value,
  };

  let serialized = borsh::to_vec(&original).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");

  // Verify structural properties match
  assert_eq!(
    original.children(),
    deserialized.children(),
    "Children count should match after deserialization"
  );
  assert_eq!(
    original.value(),
    deserialized.value(),
    "Value should match after deserialization"
  );
}

#[test]
fn test_tree_extreme_values() {
  // Test with maximum u64 values
  let addr = random_address();
  let balance = ExternalBalance {
    coin: ExternalCoin::Bitcoin,
    amount: Amount(u64::MAX / 2), // Avoid overflow
  };
  let payment = Payment::new(addr, balance);
  let value = u64::MAX / 2;

  let tree = TreeTransaction::<TestAddress>::Leaves {
    payments: vec![payment],
    value,
  };

  let serialized = borsh::to_vec(&tree).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");
  let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

  assert_eq!(serialized, reserialized, "Extreme value serialization roundtrip failed");
  assert_eq!(deserialized.value(), u64::MAX / 2);
}

#[test]
fn test_tree_branch_with_mixed_depths() {
  // Create a complex tree structure with mixed depths
  let mut leaf_1_payments = vec![random_payment(ExternalCoin::Bitcoin)];
  let leaf_1_value = leaf_1_payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
  let leaf_1 = TreeTransaction::<TestAddress>::Leaves {
    payments: leaf_1_payments,
    value: leaf_1_value,
  };

  let mut leaf_2_payments = vec![random_payment(ExternalCoin::Ether), random_payment(ExternalCoin::Ether)];
  let leaf_2_value = leaf_2_payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
  let leaf_2 = TreeTransaction::<TestAddress>::Leaves {
    payments: leaf_2_payments,
    value: leaf_2_value,
  };

  let mut leaf_3_payments = vec![
    random_payment(ExternalCoin::Dai),
    random_payment(ExternalCoin::Dai),
    random_payment(ExternalCoin::Dai),
  ];
  let leaf_3_value = leaf_3_payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
  let leaf_3 = TreeTransaction::<TestAddress>::Leaves {
    payments: leaf_3_payments,
    value: leaf_3_value,
  };

  let branch_1_value = leaf_1_value + leaf_2_value;
  let branch_1 = TreeTransaction::<TestAddress>::Branch {
    children: vec![leaf_1, leaf_2],
    value: branch_1_value,
  };

  let root_value = branch_1_value + leaf_3_value;
  let root = TreeTransaction::<TestAddress>::Branch {
    children: vec![branch_1, leaf_3],
    value: root_value,
  };

  let serialized = borsh::to_vec(&root).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");
  let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

  assert_eq!(serialized, reserialized, "Mixed depth structure serialization roundtrip failed");
  assert_eq!(deserialized.value(), root_value, "Root value should be preserved");
}

#[test]
fn test_tree_serialization_consistency() {
  // Verify that serializing the same tree multiple times produces identical bytes
  let mut payments = vec![random_payment(ExternalCoin::Bitcoin)];
  let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
  let tree = TreeTransaction::<TestAddress>::Leaves { payments, value };

  let ser1 = borsh::to_vec(&tree).expect("Serialization 1 failed");
  let ser2 = borsh::to_vec(&tree).expect("Serialization 2 failed");
  let ser3 = borsh::to_vec(&tree).expect("Serialization 3 failed");

  assert_eq!(ser1, ser2, "Serialization should be deterministic (1 vs 2)");
  assert_eq!(ser2, ser3, "Serialization should be deterministic (2 vs 3)");
}

#[test]
fn test_tree_clone_and_serialize() {
  // Test that cloned trees serialize identically
  let mut payments = vec![
    random_payment(ExternalCoin::Ether),
    random_payment(ExternalCoin::Ether),
  ];
  let value = payments.iter().map(|p| p.balance().amount.0).sum::<u64>();
  let original = TreeTransaction::<TestAddress>::Leaves { payments, value };

  let cloned = original.clone();

  let ser_original = borsh::to_vec(&original).expect("Serialization failed");
  let ser_cloned = borsh::to_vec(&cloned).expect("Serialization failed");

  assert_eq!(
    ser_original, ser_cloned,
    "Cloned tree should serialize identically"
  );
}

#[test]
fn test_tree_empty_branch_children() {
  // Test Branch with empty children list (edge case)
  let branch: TreeTransaction<TestAddress> = TreeTransaction::Branch {
    children: vec![],
    value: 0,
  };

  assert_eq!(branch.children(), 0, "Empty branch should have 0 children");
  assert_eq!(branch.value(), 0, "Empty branch should have 0 value");

  let serialized = borsh::to_vec(&branch).expect("Serialization failed");
  let deserialized = TreeTransaction::<TestAddress>::try_from_slice(&serialized)
    .expect("Deserialization failed");
  let reserialized = borsh::to_vec(&deserialized).expect("Reserialization failed");

  assert_eq!(serialized, reserialized, "Empty branch serialization roundtrip failed");
}
