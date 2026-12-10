import type { PartnerDepositEntryItem } from './partner-deposit-entry-item';

export interface PartnerDepositListEnvelope {
  code: 0;
  traceId: string;
  data: { item: PartnerDepositEntryItem[]; };
}
