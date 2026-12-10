export interface PartnerItem {
  /** Partner id. */
  id: string;
  /** Partner uuid. */
  uuid: string;
  /** Partner display name. */
  name: string;
  /** Contact name. */
  contactName: string;
  /** Contact phone. */
  phone: string;
  /** Contact email. */
  email: string;
  /** Partner level number. */
  levelNo: number;
  /** Parent partner id (null = top level). */
  parentPartnerId?: string;
  /** Bound IAM user account id (null = not bound yet). */
  userAccountId: string;
  /** Partner status. */
  status: 'PENDING' | 'ACTIVE' | 'SUSPENDED' | 'CLOSED';
  /** Recorded join fee amount. */
  joinFeeAmount: string;
  /** Join fee status. */
  joinFeeStatus: 'UNPAID' | 'PAID';
  /** Join timestamp. */
  joinedAt?: string | null;
  /** Operator id that created the partner. */
  ownerId: string;
  /** Remark. */
  remark: string;
  /** Created timestamp. */
  createdAt: string;
  /** Updated timestamp. */
  updatedAt: string;
  /** Compact active territory summary. */
  territorySummary: string;
  /** Partner subject type. Franchisee tiers (L4+) require ORGANIZATION. */
  subjectType: 'INDIVIDUAL' | 'ORGANIZATION';
  /** Organization legal name; empty for individual partners. */
  organizationName: string;
  /** Unified social credit code (18 characters); required for organization partners. */
  unifiedSocialCreditCode: string;
  /** Legal representative of the organization. */
  legalRepresentative: string;
  /** Registered address of the organization. */
  registeredAddress: string;
  /** Business license document URL. */
  businessLicenseUrl: string;
}
