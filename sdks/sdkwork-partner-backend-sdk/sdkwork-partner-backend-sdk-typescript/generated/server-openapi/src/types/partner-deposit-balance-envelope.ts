import type { PartnerDepositBalanceItem } from './partner-deposit-balance-item';

export interface PartnerDepositBalanceEnvelope {
  code: 0;
  traceId: string;
  data: { item: PartnerDepositBalanceItem; };
}
