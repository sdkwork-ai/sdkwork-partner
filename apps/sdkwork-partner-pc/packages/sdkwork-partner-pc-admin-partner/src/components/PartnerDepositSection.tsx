import { useCallback, useEffect, useState, type FormEvent } from 'react';
import { Landmark, Pencil, Plus, RefreshCw, X } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import type {
  AdminPartnerDepositEntryRequest,
  PartnerDepositBalanceItem,
  PartnerDepositEntryItem,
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

interface DepositFormState {
  entryType: 'CHARGE' | 'REFUND' | 'ADJUST';
  direction: 'CREDIT' | 'DEBIT';
  amount: string;
  status: 'PENDING' | 'SETTLED';
  occurredAt: string;
  reference: string;
  remark: string;
}

function toDateTimeInput(value: string | null | undefined): string {
  if (!value) return '';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return '';
  const pad = (part: number) => String(part).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

function emptyForm(): DepositFormState {
  return {
    entryType: 'CHARGE',
    direction: 'CREDIT',
    amount: '',
    status: 'PENDING',
    occurredAt: toDateTimeInput(new Date().toISOString()),
    reference: '',
    remark: '',
  };
}

function formFrom(item: PartnerDepositEntryItem): DepositFormState {
  return {
    entryType: item.entryType,
    direction: item.direction,
    amount: item.amount,
    status: item.status,
    occurredAt: toDateTimeInput(item.occurredAt),
    reference: item.reference,
    remark: item.remark,
  };
}

export function PartnerDepositSection({ partner }: { partner: PartnerItem }) {
  const { t } = useTranslation();
  const [entries, setEntries] = useState<PartnerDepositEntryItem[]>([]);
  const [balance, setBalance] = useState<PartnerDepositBalanceItem | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [editing, setEditing] = useState<PartnerDepositEntryItem | null>(null);
  const [isFormOpen, setIsFormOpen] = useState(false);
  const [form, setForm] = useState<DepositFormState>(emptyForm);

  const load = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const [list, current] = await Promise.all([
        partnerService.partners.deposits.list(partner.id),
        partnerService.partners.deposits.balance(partner.id),
      ]);
      setEntries(list);
      setBalance(current);
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.deposit.loadFailed', {
        defaultValue: 'Deposit ledger could not be loaded.',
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
  const openEdit = (item: PartnerDepositEntryItem) => {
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
    const input: AdminPartnerDepositEntryRequest = {
      entryType: form.entryType,
      direction: form.entryType === 'ADJUST' ? form.direction : undefined,
      amount: form.amount,
      status: form.status,
      occurredAt: new Date(form.occurredAt).toISOString(),
      reference: form.reference.trim(),
      remark: form.remark.trim(),
    };
    try {
      if (editing) {
        await partnerService.partners.deposits.update(partner.id, editing.id, input);
      } else {
        await partnerService.partners.deposits.create(partner.id, input);
      }
      setIsFormOpen(false);
      setEditing(null);
      await load();
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.deposit.saveFailed', {
        defaultValue: 'Deposit entry could not be saved.',
      })));
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Section
      title={t('admin.partner.partners.deposit.title', { defaultValue: 'Deposit ledger' })}
      action={(
        <div className="flex items-center gap-2">
          <button type="button" className={secondaryButtonClass} onClick={() => void load()} disabled={isLoading}>
            <RefreshCw className="h-4 w-4" />
          </button>
          <button type="button" className={primaryButtonClass} onClick={openCreate} data-partner-deposit-add>
            <Plus className="h-4 w-4" />
            {t('admin.partner.partners.deposit.add', { defaultValue: 'New entry' })}
          </button>
        </div>
      )}
    >
      <InlineError message={error} />
      <div className="mb-3 grid gap-2 sm:grid-cols-2">
        <div className="rounded-lg border border-slate-200 bg-slate-50 p-3 dark:border-white/10 dark:bg-white/5">
          <div className="text-xs text-slate-500">{t('admin.partner.partners.deposit.balance', { defaultValue: 'Settled balance' })}</div>
          <div className="mt-1 flex items-center gap-2 text-lg font-semibold"><Landmark className="h-4 w-4" />{balance?.balance ?? '0.00'}</div>
        </div>
        <div className="rounded-lg border border-slate-200 bg-slate-50 p-3 dark:border-white/10 dark:bg-white/5">
          <div className="text-xs text-slate-500">{t('admin.partner.partners.deposit.pending', { defaultValue: 'Pending net' })}</div>
          <div className="mt-1 text-lg font-semibold">{balance?.pendingBalance ?? '0.00'}</div>
        </div>
      </div>
      {isFormOpen ? (
        <form className="mb-4 rounded-lg border border-slate-200 p-3 dark:border-white/10" onSubmit={submit}>
          <div className="mb-2 flex items-center justify-between">
            <div className="text-sm font-semibold">
              {editing
                ? t('admin.partner.partners.deposit.editTitle', { defaultValue: 'Edit deposit entry' })
                : t('admin.partner.partners.deposit.createTitle', { defaultValue: 'New deposit entry' })}
            </div>
            <button type="button" className={secondaryButtonClass} onClick={closeForm} disabled={isSaving}><X className="h-4 w-4" /></button>
          </div>
          <div className="grid gap-3 sm:grid-cols-2">
            <Field label={t('admin.partner.partners.deposit.entryType', { defaultValue: 'Entry type' })} required>
              <select className={inputClass} value={form.entryType} onChange={(e) => setForm({ ...form, entryType: e.target.value as DepositFormState['entryType'] })}>
                <option value="CHARGE">CHARGE</option>
                <option value="REFUND">REFUND</option>
                <option value="ADJUST">ADJUST</option>
              </select>
            </Field>
            {form.entryType === 'ADJUST' ? (
              <Field label={t('admin.partner.partners.deposit.direction', { defaultValue: 'Direction' })}>
                <select className={inputClass} value={form.direction} onChange={(e) => setForm({ ...form, direction: e.target.value as DepositFormState['direction'] })}>
                  <option value="CREDIT">CREDIT</option>
                  <option value="DEBIT">DEBIT</option>
                </select>
              </Field>
            ) : null}
            <Field label={t('admin.partner.partners.deposit.amount', { defaultValue: 'Amount' })} required>
              <input className={inputClass} inputMode="decimal" required value={form.amount} onChange={(e) => setForm({ ...form, amount: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.deposit.status', { defaultValue: 'Status' })}>
              <select className={inputClass} value={form.status} onChange={(e) => setForm({ ...form, status: e.target.value as DepositFormState['status'] })}>
                <option value="PENDING">PENDING</option>
                <option value="SETTLED">SETTLED</option>
              </select>
            </Field>
            <Field label={t('admin.partner.partners.deposit.occurredAt', { defaultValue: 'Occurred at' })} required>
              <input type="datetime-local" className={inputClass} required value={form.occurredAt} onChange={(e) => setForm({ ...form, occurredAt: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.deposit.reference', { defaultValue: 'Reference' })}>
              <input className={inputClass} value={form.reference} onChange={(e) => setForm({ ...form, reference: e.target.value })} />
            </Field>
            <Field label={t('admin.partner.partners.deposit.remark', { defaultValue: 'Remark' })}>
              <input className={inputClass} value={form.remark} onChange={(e) => setForm({ ...form, remark: e.target.value })} />
            </Field>
          </div>
          <div className="mt-3 flex justify-end gap-2">
            <button type="button" className={secondaryButtonClass} onClick={closeForm} disabled={isSaving}>{t('common.actions.cancel', { defaultValue: 'Cancel' })}</button>
            <button type="submit" className={primaryButtonClass} disabled={isSaving}>{isSaving ? t('common.actions.saving', { defaultValue: 'Saving…' }) : t('common.actions.save', { defaultValue: 'Save' })}</button>
          </div>
        </form>
      ) : null}
      {isLoading ? (
        <p className="text-xs text-slate-500">{t('common.actions.loading', { defaultValue: 'Loading…' })}</p>
      ) : entries.length === 0 ? (
        <p className="text-xs text-slate-500">{t('admin.partner.partners.deposit.empty', { defaultValue: 'No deposit entries recorded.' })}</p>
      ) : (
        <div className="grid gap-2">
          {entries.map((item) => (
            <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 p-3 text-sm dark:border-white/10" key={item.id}>
              <div>
                <div className="font-semibold">{item.entryType} {item.entryType === 'ADJUST' ? `(${item.direction})` : ''} · {item.amount}</div>
                <div className="text-xs text-slate-500">{formatDateTime(item.occurredAt)} {item.reference ? `· ${item.reference}` : ''}</div>
                {item.remark ? <div className="text-xs text-slate-500">{item.remark}</div> : null}
              </div>
              <div className="flex items-center gap-2">
                <span className={`rounded px-2 py-0.5 text-[11px] font-medium ${item.status === 'SETTLED' ? 'bg-emerald-50 text-emerald-700' : 'bg-amber-50 text-amber-700'}`}>{item.status}</span>
                {item.status === 'PENDING' ? (
                  <button type="button" className={secondaryButtonClass} onClick={() => openEdit(item)} disabled={isSaving}><Pencil className="h-3.5 w-3.5" /></button>
                ) : null}
              </div>
            </div>
          ))}
        </div>
      )}
    </Section>
  );
}
