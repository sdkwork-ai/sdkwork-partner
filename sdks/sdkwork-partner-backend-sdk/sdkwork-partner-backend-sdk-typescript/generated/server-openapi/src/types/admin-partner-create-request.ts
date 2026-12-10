export interface AdminPartnerCreateRequest {
  /** Partner display name. */
  name: string;
  /** Contact name. */
  contactName?: string;
  /** Contact phone. */
  phone?: string;
  /** Contact email. */
  email?: string;
  /** Partner level number. */
  levelNo: number;
  /** Parent partner id (null = top level). */
  parentPartnerId?: string;
  /** Bound IAM user account id (optional at creation; bind later from the partner list). */
  userAccountId?: string;
  /** Remark. */
  remark?: string;
  /** Partner subject type. Franchisee tiers (L4+) require ORGANIZATION. */
  subjectType?: 'INDIVIDUAL' | 'ORGANIZATION';
  /** Organization legal name; empty for individual partners. */
  organizationName?: string;
  /** Unified social credit code (18 characters); required for organization partners. */
  unifiedSocialCreditCode?: string;
  /** Legal representative of the organization. */
  legalRepresentative?: string;
  /** Registered address of the organization. */
  registeredAddress?: string;
  /** Business license document URL. */
  businessLicenseUrl?: string;
}
