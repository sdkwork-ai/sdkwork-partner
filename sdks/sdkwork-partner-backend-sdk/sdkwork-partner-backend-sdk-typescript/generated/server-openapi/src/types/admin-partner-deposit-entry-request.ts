export interface AdminPartnerDepositEntryRequest {
  entryType: 'CHARGE' | 'REFUND' | 'ADJUST';
  direction?: 'CREDIT' | 'DEBIT';
  /** Deposit amount (decimal string, > 0). */
  amount: string;
  status?: 'PENDING' | 'SETTLED';
  occurredAt: string;
  reference?: string;
  remark?: string;
}
