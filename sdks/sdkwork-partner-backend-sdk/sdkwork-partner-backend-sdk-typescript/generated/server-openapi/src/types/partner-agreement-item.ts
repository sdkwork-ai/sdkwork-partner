export interface PartnerAgreementItem {
  /** Agreement id. */
  id: string;
  uuid: string;
  /** Partner id. */
  partnerId: string;
  agreementNo: string;
  title: string;
  startDate: string;
  endDate?: string | null;
  signedAt?: string | null;
  fileUrl: string;
  status: 'DRAFT' | 'ACTIVE' | 'EXPIRED' | 'TERMINATED';
  remark: string;
  createdAt: string;
  updatedAt: string;
}
