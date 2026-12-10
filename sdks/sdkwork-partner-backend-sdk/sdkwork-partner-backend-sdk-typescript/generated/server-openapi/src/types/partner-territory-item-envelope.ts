import type { PartnerTerritoryItem } from './partner-territory-item';

export interface PartnerTerritoryItemEnvelope {
  code: 0;
  traceId: string;
  data: { item: PartnerTerritoryItem; };
}
