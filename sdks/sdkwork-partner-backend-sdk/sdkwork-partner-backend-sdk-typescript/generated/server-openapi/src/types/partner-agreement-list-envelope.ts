import type { PartnerAgreementItem } from './partner-agreement-item';

export interface PartnerAgreementListEnvelope {
  code: 0;
  traceId: string;
  data: { item: PartnerAgreementItem[]; };
}
