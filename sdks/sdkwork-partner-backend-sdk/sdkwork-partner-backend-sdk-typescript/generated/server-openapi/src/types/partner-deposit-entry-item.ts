export interface PartnerDepositEntryItem {
  /** Deposit entry id. */
  id: string;
  uuid: string;
  /** Partner id. */
  partnerId: string;
  entryType: 'CHARGE' | 'REFUND' | 'ADJUST';
  direction: 'CREDIT' | 'DEBIT';
  /** Deposit amount (decimal string). */
  amount: string;
  status: 'PENDING' | 'SETTLED';
  occurredAt: string;
  reference: string;
  remark: string;
  createdAt: string;
  updatedAt: string;
}
