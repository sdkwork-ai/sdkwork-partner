export interface PartnerTerritoryItem {
  id: string;
  uuid: string;
  partnerId: string;
  level: 'CITY' | 'PROVINCE' | 'REGION' | 'NATIONAL';
  provinceCode: string;
  provinceName: string;
  cityCode: string;
  cityName: string;
  exclusive: boolean;
  validFrom: string;
  validTo: string | null;
  status: 'ACTIVE' | 'DISABLED';
  remark: string;
  createdAt: string;
  updatedAt: string;
}
