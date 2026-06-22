use super::{
    compressed_proof::CompressedProof,
    cpi_context::CompressedCpiContext,
    data::{
        NewAddressParamsAssignedPacked, OutputCompressedAccountWithPackedContext,
        PackedReadOnlyAddress,
    },
};
use crate::lca::{
    compressed_account::{
        CompressedAccount, CompressedAccountData, PackedCompressedAccountWithMerkleContext,
        PackedMerkleContext, PackedReadOnlyCompressedAccount,
    },
    discriminators::DISCRIMINATOR_INVOKE_CPI_WITH_READ_ONLY,
    instruction_data::traits::LightInstructionData,
    pubkey::Pubkey,
    InstructionDiscriminator, Vec,
};

#[repr(C)]
#[cfg_attr(
    all(feature = "std", feature = "anchor"),
    derive(anchor_lang::AnchorDeserialize, anchor_lang::AnchorSerialize)
)]
#[cfg_attr(
    not(feature = "anchor"),
    derive(borsh::BorshDeserialize, borsh::BorshSerialize)
)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct InAccount {
    pub discriminator: [u8; 8],
    /// Data hash
    pub data_hash: [u8; 32],
    /// Merkle tree context.
    pub merkle_context: PackedMerkleContext,
    /// Root index.
    pub root_index: u16,
    /// Lamports.
    pub lamports: u64,
    /// Optional address.
    pub address: Option<[u8; 32]>,
}

impl From<PackedCompressedAccountWithMerkleContext> for InAccount {
    fn from(value: PackedCompressedAccountWithMerkleContext) -> Self {
        Self {
            discriminator: value
                .compressed_account
                .data
                .as_ref()
                .expect("Into InAccount expected data to exist.")
                .discriminator,
            merkle_context: value.merkle_context,
            data_hash: value
                .compressed_account
                .data
                .as_ref()
                .expect("Into InAccount expected data to exist.")
                .data_hash,
            root_index: value.root_index,
            lamports: value.compressed_account.lamports,
            address: value.compressed_account.address,
        }
    }
}

impl From<InAccount> for PackedCompressedAccountWithMerkleContext {
    fn from(value: InAccount) -> Self {
        Self {
            read_only: false,
            merkle_context: value.merkle_context,
            root_index: value.root_index,
            compressed_account: CompressedAccount {
                owner: Pubkey::default(), // Placeholder, as owner is not part of InAccount
                address: value.address,
                lamports: value.lamports,
                data: Some(CompressedAccountData {
                    discriminator: value.discriminator,
                    data: Vec::new(),
                    data_hash: value.data_hash,
                }),
            },
        }
    }
}

impl InAccount {
    pub fn into_packed_compressed_account_with_merkle_context(
        &self,
        owner: Pubkey,
    ) -> PackedCompressedAccountWithMerkleContext {
        PackedCompressedAccountWithMerkleContext {
            read_only: false,
            merkle_context: self.merkle_context,
            root_index: self.root_index,
            compressed_account: CompressedAccount {
                owner,
                address: self.address,
                lamports: self.lamports,
                data: Some(CompressedAccountData {
                    data: Vec::new(),
                    discriminator: self.discriminator,
                    data_hash: self.data_hash,
                }),
            },
        }
    }
}

#[repr(C)]
#[cfg_attr(
    all(feature = "std", feature = "anchor"),
    derive(anchor_lang::AnchorDeserialize, anchor_lang::AnchorSerialize)
)]
#[cfg_attr(
    not(feature = "anchor"),
    derive(borsh::BorshDeserialize, borsh::BorshSerialize)
)]
#[derive(Debug, PartialEq, Default, Clone)]
pub struct InstructionDataInvokeCpiWithReadOnly {
    /// 0 With program ids
    /// 1 without program ids
    pub mode: u8,
    pub bump: u8,
    pub invoking_program_id: Pubkey,
    /// If compress_or_decompress_lamports > 0 -> expect sol_pool_pda
    pub compress_or_decompress_lamports: u64,
    /// -> expect account decompression_recipient
    pub is_compress: bool,
    pub with_cpi_context: bool,
    pub with_transaction_hash: bool,
    pub cpi_context: CompressedCpiContext,
    pub proof: Option<CompressedProof>,
    pub new_address_params: Vec<NewAddressParamsAssignedPacked>,
    pub input_compressed_accounts: Vec<InAccount>,
    pub output_compressed_accounts: Vec<OutputCompressedAccountWithPackedContext>,
    pub read_only_addresses: Vec<PackedReadOnlyAddress>,
    pub read_only_accounts: Vec<PackedReadOnlyCompressedAccount>,
}

impl InstructionDataInvokeCpiWithReadOnly {
    pub fn new(invoking_program_id: Pubkey, bump: u8, proof: Option<CompressedProof>) -> Self {
        Self {
            invoking_program_id,
            bump,
            proof,
            mode: 1,
            ..Default::default()
        }
    }

    #[must_use = "mode_v1 returns a new value"]
    pub fn mode_v1(mut self) -> Self {
        self.mode = 0;
        self
    }

    #[must_use = "write_to_cpi_context_set returns a new value"]
    pub fn write_to_cpi_context_set(mut self) -> Self {
        self.with_cpi_context = true;
        self.cpi_context = CompressedCpiContext::set();
        self
    }

    #[must_use = "write_to_cpi_context_first returns a new value"]
    pub fn write_to_cpi_context_first(mut self) -> Self {
        self.with_cpi_context = true;
        self.cpi_context = CompressedCpiContext::first();
        self
    }

    #[must_use = "execute_with_cpi_context returns a new value"]
    pub fn execute_with_cpi_context(mut self) -> Self {
        self.with_cpi_context = true;
        self
    }

    #[must_use = "with_with_transaction_hash returns a new value"]
    pub fn with_with_transaction_hash(mut self, with_transaction_hash: bool) -> Self {
        self.with_transaction_hash = with_transaction_hash;
        self
    }

    #[must_use = "with_cpi_context returns a new value"]
    pub fn with_cpi_context(mut self, cpi_context: CompressedCpiContext) -> Self {
        self.cpi_context = cpi_context;
        self
    }

    #[must_use = "with_proof returns a new value"]
    pub fn with_proof(mut self, proof: Option<CompressedProof>) -> Self {
        self.proof = proof;
        self
    }

    #[must_use = "with_new_addresses returns a new value"]
    pub fn with_new_addresses(
        mut self,
        new_address_params: &[NewAddressParamsAssignedPacked],
    ) -> Self {
        if !new_address_params.is_empty() {
            self.new_address_params
                .extend_from_slice(new_address_params);
        }
        self
    }

    #[must_use = "with_input_compressed_accounts returns a new value"]
    pub fn with_input_compressed_accounts(
        mut self,
        input_compressed_accounts: &[InAccount],
    ) -> Self {
        if !input_compressed_accounts.is_empty() {
            self.input_compressed_accounts
                .extend_from_slice(input_compressed_accounts);
        }
        self
    }

    #[must_use = "with_output_compressed_accounts returns a new value"]
    pub fn with_output_compressed_accounts(
        mut self,
        output_compressed_accounts: &[OutputCompressedAccountWithPackedContext],
    ) -> Self {
        if !output_compressed_accounts.is_empty() {
            self.output_compressed_accounts
                .extend_from_slice(output_compressed_accounts);
        }
        self
    }

    #[must_use = "with_read_only_addresses returns a new value"]
    pub fn with_read_only_addresses(
        mut self,
        read_only_addresses: &[PackedReadOnlyAddress],
    ) -> Self {
        if !read_only_addresses.is_empty() {
            self.read_only_addresses
                .extend_from_slice(read_only_addresses);
        }
        self
    }

    #[must_use = "with_read_only_accounts returns a new value"]
    pub fn with_read_only_accounts(
        mut self,
        read_only_accounts: &[PackedReadOnlyCompressedAccount],
    ) -> Self {
        if !read_only_accounts.is_empty() {
            self.read_only_accounts
                .extend_from_slice(read_only_accounts);
        }
        self
    }
}

impl InstructionDiscriminator for InstructionDataInvokeCpiWithReadOnly {
    fn discriminator(&self) -> &'static [u8] {
        &DISCRIMINATOR_INVOKE_CPI_WITH_READ_ONLY
    }
}

impl LightInstructionData for InstructionDataInvokeCpiWithReadOnly {}
