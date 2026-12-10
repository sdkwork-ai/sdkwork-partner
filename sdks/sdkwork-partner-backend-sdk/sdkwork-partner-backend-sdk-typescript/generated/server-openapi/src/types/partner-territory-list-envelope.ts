import type { PartnerTerritoryItem } from './partner-territory-item';

export interface PartnerTerritoryListEnvelope {
  code: 0;
  traceId: string;
  data: { item: PartnerTerritoryItem[]; };
}
