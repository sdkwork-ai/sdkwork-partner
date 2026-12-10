export interface AdminPartnerTerritoryUpdateRequest {
  level: 'CITY' | 'PROVINCE' | 'REGION' | 'NATIONAL';
  provinceCode?: string;
  provinceName?: string;
  cityCode?: string;
  cityName?: string;
  exclusive?: boolean;
  validFrom: string;
  validTo?: string | null;
  remark?: string;
  status?: 'ACTIVE' | 'DISABLED';
}
