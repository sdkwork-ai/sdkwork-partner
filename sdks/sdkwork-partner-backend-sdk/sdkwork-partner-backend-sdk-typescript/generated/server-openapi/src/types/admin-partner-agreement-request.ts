export interface AdminPartnerAgreementRequest {
  agreementNo: string;
  title?: string;
  startDate: string;
  endDate?: string | null;
  signedAt?: string | null;
  fileUrl?: string;
  status?: 'DRAFT' | 'ACTIVE' | 'EXPIRED' | 'TERMINATED';
  remark?: string;
}
