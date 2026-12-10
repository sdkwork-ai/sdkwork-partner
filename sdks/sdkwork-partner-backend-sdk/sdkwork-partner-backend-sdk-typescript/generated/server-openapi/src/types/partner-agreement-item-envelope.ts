import type { PartnerAgreementItem } from './partner-agreement-item';

export interface PartnerAgreementItemEnvelope {
  code: 0;
  traceId: string;
  data: { item: PartnerAgreementItem; };
}
