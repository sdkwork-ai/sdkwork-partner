import { useCallback, useEffect, useState, type FormEvent } from 'react';
import { FileSignature, Pencil, Plus, RefreshCw, Trash2, X } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import type {
  AdminPartnerAgreementRequest,
  PartnerAgreementItem,
  PartnerItem,
} from '@sdkwork/partner-backend-sdk';
import {
  errorMessage,
  Field,
  formatDateTime,
  InlineError,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  Section,
} from '@sdkwork/partner-pc-admin-core/ui';

import { partnerService } from '../services/partnerService';

interface AgreementFormState {
  agreementNo: string;
  title: string;
  startDate: string;
  endDate: string;
  signedAt: string;
  fileUrl: string;
  status: 'DRAFT' | 'ACTIVE' | 'EXPIRED' | 'TERMINATED';
  remark: string;
}

function toDateInput(value: string | null | undefined): string {
  return value ? value.slice(0, 10) : '';
}

function toDateTimeInput(value: string | null | undefined): string {
  if (!value) return '';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return '';
  const pad = (part: number) => String(part).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

function toIso(value: string): string | undefined {
  if (!value) return undefined;
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? undefined : date.toISOString();
}

function emptyForm(): AgreementFormState {
  return {
    agreementNo: '',
    title: '',
    startDate: new Date().toISOString().slice(0, 10),
    endDate: '',
    signedAt: '',
    fileUrl: '',
    status: 'DRAFT',
    remark: '',
  };
}

function formFrom(item: PartnerAgreementItem): AgreementFormState {
  return {
    agreementNo: item.agreementNo,
    title: item.title,
    startDate: item.startDate,
    endDate: item.endDate ?? '',
    signedAt: toDateTimeInput(item.signedAt),
    fileUrl: item.fileUrl,
    status: item.status as AgreementFormState['status'],
    remark: item.remark,
  };
}

export function PartnerAgreementSection({ partner }: { partner: PartnerItem }) {
  const { t } = useTranslation();
  const [items, setItems] = useState<PartnerAgreementItem[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [editing, setEditing] = useState<PartnerAgreementItem | null>(null);
  const [isFormOpen, setIsFormOpen] = useState(false);
  const [form, setForm] = useState<AgreementFormState>(emptyForm);

  const load = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      setItems(await partnerService.partners.agreements.list(partner.id));
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.agreement.loadFailed', {
        defaultValue: 'Agreements could not be loaded.',
      })));
    } finally {
      setIsLoading(false);
    }
  }, [partner.id, t]);

  useEffect(() => {
    void load();
  }, [load]);

  const openCreate = () => {
    setEditing(null);
    setForm(emptyForm());
    setIsFormOpen(true);
  };
  const openEdit = (item: PartnerAgreementItem) => {
    setEditing(item);
    setForm(formFrom(item));
    setIsFormOpen(true);
  };
  const closeForm = () => {
    if (isSaving) return;
    setIsFormOpen(false);
    setEditing(null);
  };

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setIsSaving(true);
    setError(null);
    const input: AdminPartnerAgreementRequest = {
      agreementNo: form.agreementNo.trim(),
      title: form.title.trim(),
      startDate: form.startDate,
      endDate: form.endDate || undefined,
      signedAt: toIso(form.signedAt),
      fileUrl: form.fileUrl.trim(),
      status: form.status,
      remark: form.remark.trim(),
    };
    try {
      if (editing) {
        await partnerService.partners.agreements.update(partner.id, editing.id, input);
      } else {
        await partnerService.partners.agreements.create(partner.id, input);
      }
      setIsFormOpen(false);
      setEditing(null);
      await load();
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.agreement.saveFailed', {
        defaultValue: 'Agreement could not be saved.',
      })));
    } finally {
      setIsSaving(false);
    }
  };

  const terminate = async (item: PartnerAgreementItem) => {
    setIsSaving(true);
    try {
      await partnerService.partners.agreements.update(partner.id, item.id, {
        agreementNo: item.agreementNo,
        title: item.title,
        startDate: item.startDate,
        endDate: item.endDate ?? undefined,
        signedAt: item.signedAt ?? undefined,
        fileUrl: item.fileUrl,
        status: 'TERMINATED',
        remark: item.remark,
      });
      await load();
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.agreement.saveFailed', {
        defaultValue: 'Agreement could not be saved.',
      })));
    } finally {
      setIsSaving(false);
    }
  };

  const remove = async (item: PartnerAgreementItem) => {
    if (!window.confirm(t('admin.partner.partners.agreement.deleteConfirm', {
      defaultValue: 'Soft-delete this agreement? The record stays in the audit history.',
    }))) return;
    setIsSaving(true);
    try {
      await partnerService.partners.agreements.delete(partner.id, item.id);
      await load();
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.agreement.deleteFailed', {
        defaultValue: 'Agreement could not be deleted.',
      })));
    } finally {
      setIsSaving(false);
    }
  };

  const isEnterprise = partner.subjectType === 'ORGANIZATION';
  return (
    <Section
      title={t('admin.partner.partners.agreement.title', { defaultValue: 'Agreements / authorization' })}
      action={(
        <div className="flex items-center gap-2">
          <button type="button" className={secondaryButtonClass} onClick={() => void load()} disabled={isLoading}>
            <RefreshCw className="h-4 w-4" />
          </button>
          <button type="button" className={primaryButtonClass} onClick={openCreate} data-partner-agreement-add>
            <Plus className="h-4 w-4" />
            {t('admin.partner.partners.agreement.add', { defaultValue: 'New agreement' })}
          </button>
        </div>
      )}
    >
      {!isEnterprise ? (
        <p className="mb-3 text-xs text-amber-700 dark:text-amber-300">
          {t('admin.partner.partners.agreement.enterpriseHint', {
            defaultValue: 'Franchise authorization letters are intended for L4+ enterprise partners; this partner is an individual.',
          })}
        </p>
      ) : null}
      <InlineError message={error} />
      {isFormOpen ? (
        <form className="mb-4 rounded-lg border border-slate-200 p-3 dark:border-white/10" onSubmit={submit}>
          <div className="mb-2 flex items-center justify-between">
            <div className="flex items-center gap-2 text-sm font-semibold">
              <FileSignature className="h-4 w-4" />
              {editing
                ? t('admin.partner.partners.agreement.editTitle', { defaultValue: 'Edit agreement' })
                : t('admin.partner.partners.agreement.createTitle', { defaultValue: 'New agreement' })}
            </div>
            <button type="button" className={secondaryButtonClass} onClick={closeForm} disabled={isSaving}>
              <X className="h-4 w-4" />
            </button>
          </div>
          <div className="grid gap-3 sm:grid-cols-2">
            <Field label={t('admin.partner.partners.agreement.no', { defaultValue: 'Agreement no.' })} required>
              <input className={inputClass} required value={form.agreementNo} onChange={(e) => setForm({ ...form, agreementNo: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.agreement.titleField', { defaultValue: 'Title' })}>
              <input className={inputClass} value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.agreement.startDate', { defaultValue: 'Start date' })} required>
              <input type="date" className={inputClass} required value={form.startDate} onChange={(e) => setForm({ ...form, startDate: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.agreement.endDate', { defaultValue: 'End date' })}>
              <input type="date" className={inputClass} value={form.endDate} onChange={(e) => setForm({ ...form, endDate: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.agreement.signedAt', { defaultValue: 'Signed at' })}>
              <input type="datetime-local" className={inputClass} value={form.signedAt} onChange={(e) => setForm({ ...form, signedAt: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.agreement.status', { defaultValue: 'Status' })}>
              <select className={inputClass} value={form.status} onChange={(e) => setForm({ ...form, status: e.target.value as AgreementFormState['status'] })}>
                {(['DRAFT', 'ACTIVE', 'EXPIRED', 'TERMINATED'] as const).map((status) => (
                  <option key={status} value={status}>{status}</option>
                ))}
              </select>
            </Field>
            <Field label={t('admin.partner.partners.agreement.fileUrl', { defaultValue: 'Document URL' })}>
              <input type="url" className={inputClass} value={form.fileUrl} onChange={(e) => setForm({ ...form, fileUrl: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.agreement.remark', { defaultValue: 'Remark' })}>
              <input className={inputClass} value={form.remark} onChange={(e) => setForm({ ...form, remark: e.target.value })} />
            </Field>
          </div>
          <div className="mt-3 flex justify-end gap-2">
            <button type="button" className={secondaryButtonClass} onClick={closeForm} disabled={isSaving}>
              {t('common.actions.cancel', { defaultValue: 'Cancel' })}
            </button>
            <button type="submit" className={primaryButtonClass} disabled={isSaving}>
              {isSaving ? t('common.actions.saving', { defaultValue: 'Saving…' }) : t('common.actions.save', { defaultValue: 'Save' })}
            </button>
          </div>
        </form>
      ) : null}
      {isLoading ? (
        <p className="text-xs text-slate-500">{t('common.actions.loading', { defaultValue: 'Loading…' })}</p>
      ) : items.length === 0 ? (
        <p className="text-xs text-slate-500">{t('admin.partner.partners.agreement.empty', { defaultValue: 'No agreement recorded.' })}</p>
      ) : (
        <div className="grid gap-2">
          {items.map((item) => {
            const expired = item.status === 'ACTIVE' && item.endDate && item.endDate < new Date().toISOString().slice(0, 10);
            return (
              <div className="rounded-lg border border-slate-200 p-3 text-sm dark:border-white/10" key={item.id}>
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="font-semibold">{item.agreementNo} {item.title ? `· ${item.title}` : ''}</div>
                  <div className="flex items-center gap-2">
                    <span className={`rounded px-2 py-0.5 text-[11px] font-medium ${item.status === 'ACTIVE' ? 'bg-emerald-50 text-emerald-700' : 'bg-slate-100 text-slate-600 dark:bg-white/10 dark:text-slate-300'}`}>
                      {item.status}
                    </span>
                    {expired ? <span className="rounded bg-amber-100 px-2 py-0.5 text-[11px] text-amber-800">{t('admin.partner.partners.agreement.expired', { defaultValue: 'Expired' })}</span> : null}
                    <button type="button" className={secondaryButtonClass} onClick={() => openEdit(item)} disabled={isSaving}><Pencil className="h-3.5 w-3.5" /></button>
                    {item.status === 'ACTIVE' ? (
                      <button type="button" className={secondaryButtonClass} onClick={() => void terminate(item)} disabled={isSaving}>{t('admin.partner.partners.agreement.terminate', { defaultValue: 'Terminate' })}</button>
                    ) : null}
                    <button type="button" className={secondaryButtonClass} onClick={() => void remove(item)} disabled={isSaving}><Trash2 className="h-3.5 w-3.5" /></button>
                  </div>
                </div>
                <div className="mt-1 grid gap-1 text-xs text-slate-500 sm:grid-cols-2">
                  <span>{item.startDate} — {item.endDate || '—'}</span>
                  <span>{t('admin.partner.partners.agreement.signedAtShort', { defaultValue: 'Signed' })}: {formatDateTime(item.signedAt)}</span>
                  {item.remark ? <span className="sm:col-span-2">{item.remark}</span> : null}
                </div>
              </div>
            );
          })}
        </div>
      )}
    </Section>
  );
}
