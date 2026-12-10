import { useCallback, useEffect, useState, type FormEvent } from 'react';
import { Ban, MapPinned, Pencil, Plus, RefreshCw, Trash2, X } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import type { PartnerTerritoryItem } from '@sdkwork/partner-backend-sdk';
import {
  ConfirmDialog,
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

type TerritoryLevel = 'CITY' | 'PROVINCE' | 'REGION' | 'NATIONAL';

interface TerritoryFormState {
  level: TerritoryLevel;
  provinceCode: string;
  provinceName: string;
  cityCode: string;
  cityName: string;
  exclusive: boolean;
  validFrom: string;
  validTo: string;
  remark: string;
  status: 'ACTIVE' | 'DISABLED';
}

function toLocalDateTime(value: string | null | undefined): string {
  if (!value) {
    return '';
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return '';
  }
  const pad = (part: number) => String(part).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

function toIso(value: string): string {
  if (!value) {
    return '';
  }
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? '' : date.toISOString();
}

function emptyForm(): TerritoryFormState {
  const now = new Date();
  now.setMinutes(0, 0, 0);
  return {
    level: 'CITY',
    provinceCode: '',
    provinceName: '',
    cityCode: '',
    cityName: '',
    exclusive: true,
    validFrom: toLocalDateTime(now.toISOString()),
    validTo: '',
    remark: '',
    status: 'ACTIVE',
  };
}

function formFrom(item: PartnerTerritoryItem): TerritoryFormState {
  return {
    level: item.level as TerritoryLevel,
    provinceCode: item.provinceCode,
    provinceName: item.provinceName,
    cityCode: item.cityCode,
    cityName: item.cityName,
    exclusive: item.exclusive,
    validFrom: toLocalDateTime(item.validFrom),
    validTo: toLocalDateTime(item.validTo),
    remark: item.remark,
    status: item.status === 'DISABLED' ? 'DISABLED' : 'ACTIVE',
  };
}

function territoryLabel(item: PartnerTerritoryItem, t: (key: string, options?: Record<string, unknown>) => string): string {
  const parts = [item.provinceName, item.cityName].filter(Boolean);
  return parts.length > 0
    ? parts.join(' / ')
    : t('admin.partner.partners.territory.national', { defaultValue: 'National' });
}

/**
 * Territory authorization block for one partner.
 *
 * A partner can hold one active authorization per level; exclusive scopes
 * conflict with other active partners. The backend enforces both rules and
 * returns 409 for a conflicting grant.
 */
export function PartnerTerritorySection({ partnerId }: { partnerId: string }) {
  const { t } = useTranslation();
  const [items, setItems] = useState<PartnerTerritoryItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [editing, setEditing] = useState<PartnerTerritoryItem | null>(null);
  const [showForm, setShowForm] = useState(false);
  const [form, setForm] = useState<TerritoryFormState>(emptyForm);
  const [deleteTarget, setDeleteTarget] = useState<PartnerTerritoryItem | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const list = await partnerService.partners.territories.list(partnerId, true);
      setItems(list);
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.territory.errors.loadFailed', {
        defaultValue: 'Failed to load territory authorizations.',
      })));
    } finally {
      setLoading(false);
    }
  }, [partnerId, t]);

  useEffect(() => {
    void load();
  }, [load]);

  const openCreate = () => {
    setEditing(null);
    setForm(emptyForm());
    setShowForm(true);
    setError(null);
  };

  const openEdit = (item: PartnerTerritoryItem) => {
    setEditing(item);
    setForm(formFrom(item));
    setShowForm(true);
    setError(null);
  };

  const closeForm = () => {
    setShowForm(false);
    setEditing(null);
  };

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      const payload = {
        level: form.level,
        provinceCode: form.provinceCode.trim(),
        provinceName: form.provinceName.trim(),
        cityCode: form.cityCode.trim(),
        cityName: form.cityName.trim(),
        exclusive: form.exclusive,
        validFrom: toIso(form.validFrom),
        validTo: form.validTo ? toIso(form.validTo) : null,
        remark: form.remark.trim(),
      };
      if (editing) {
        await partnerService.partners.territories.update(partnerId, editing.id, {
          ...payload,
          status: form.status,
        });
      } else {
        await partnerService.partners.territories.create(partnerId, payload);
      }
      closeForm();
      await load();
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.territory.errors.saveFailed', {
        defaultValue: 'Failed to save territory authorization.',
      })));
    } finally {
      setBusy(false);
    }
  };

  const disable = async (item: PartnerTerritoryItem) => {
    setBusy(true);
    setError(null);
    try {
      await partnerService.partners.territories.update(partnerId, item.id, {
        level: item.level as TerritoryLevel,
        provinceCode: item.provinceCode,
        provinceName: item.provinceName,
        cityCode: item.cityCode,
        cityName: item.cityName,
        exclusive: item.exclusive,
        validFrom: item.validFrom,
        validTo: item.validTo,
        status: 'DISABLED',
        remark: item.remark,
      });
      await load();
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.territory.errors.saveFailed', {
        defaultValue: 'Failed to save territory authorization.',
      })));
    } finally {
      setBusy(false);
    }
  };

  const remove = async () => {
    if (!deleteTarget) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await partnerService.partners.territories.delete(partnerId, deleteTarget.id);
      setDeleteTarget(null);
      await load();
    } catch (cause) {
      setError(errorMessage(cause, t('admin.partner.partners.territory.errors.deleteFailed', {
        defaultValue: 'Failed to revoke territory authorization.',
      })));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Section
      title={t('admin.partner.partners.territory.title', { defaultValue: 'Territory authorization' })}
      action={(
        <button type="button" className={`${secondaryButtonClass} text-xs`} onClick={openCreate} disabled={busy}>
          <Plus className="h-3.5 w-3.5" />
          {t('admin.partner.partners.territory.add', { defaultValue: 'Grant territory' })}
        </button>
      )}
    >
      <InlineError message={error} />
      {showForm ? (
        <form className="mb-4 grid gap-3 rounded-lg border border-slate-200 p-3 dark:border-white/10" onSubmit={submit}>
          <div className="grid gap-3 sm:grid-cols-2">
            <Field label={t('admin.partner.partners.territory.level', { defaultValue: 'Level' })}>
              <select
                className={inputClass}
                value={form.level}
                onChange={(event) => setForm((current) => ({ ...current, level: event.target.value as TerritoryLevel }))}
              >
                <option value="CITY">CITY</option>
                <option value="PROVINCE">PROVINCE</option>
                <option value="REGION">REGION</option>
                <option value="NATIONAL">NATIONAL</option>
              </select>
            </Field>
            <Field label={t('admin.partner.partners.territory.exclusive', { defaultValue: 'Exclusive' })}>
              <label className="flex h-9 items-center gap-2 text-sm">
                <input
                  type="checkbox"
                  checked={form.exclusive}
                  onChange={(event) => setForm((current) => ({ ...current, exclusive: event.target.checked }))}
                />
                {t('admin.partner.partners.territory.exclusiveHint', { defaultValue: 'Only this partner may operate the scope' })}
              </label>
            </Field>
            {form.level !== 'NATIONAL' ? (
              <>
                <Field label={t('admin.partner.partners.territory.provinceCode', { defaultValue: 'Province code' })}>
                  <input
                    className={inputClass}
                    value={form.provinceCode}
                    onChange={(event) => setForm((current) => ({ ...current, provinceCode: event.target.value }))}
                    placeholder="440000"
                  />
                </Field>
                <Field label={t('admin.partner.partners.territory.provinceName', { defaultValue: 'Province name' })}>
                  <input
                    className={inputClass}
                    value={form.provinceName}
                    onChange={(event) => setForm((current) => ({ ...current, provinceName: event.target.value }))}
                    placeholder="广东省"
                  />
                </Field>
              </>
            ) : null}
            {form.level === 'CITY' ? (
              <>
                <Field label={t('admin.partner.partners.territory.cityCode', { defaultValue: 'City code' })}>
                  <input
                    className={inputClass}
                    value={form.cityCode}
                    onChange={(event) => setForm((current) => ({ ...current, cityCode: event.target.value }))}
                    placeholder="440300"
                  />
                </Field>
                <Field label={t('admin.partner.partners.territory.cityName', { defaultValue: 'City name' })}>
                  <input
                    className={inputClass}
                    value={form.cityName}
                    onChange={(event) => setForm((current) => ({ ...current, cityName: event.target.value }))}
                    placeholder="深圳市"
                  />
                </Field>
              </>
            ) : null}
            <Field label={t('admin.partner.partners.territory.validFrom', { defaultValue: 'Valid from' })}>
              <input
                className={inputClass}
                type="datetime-local"
                value={form.validFrom}
                onChange={(event) => setForm((current) => ({ ...current, validFrom: event.target.value }))}
                required
              />
            </Field>
            <Field label={t('admin.partner.partners.territory.validTo', { defaultValue: 'Valid to' })}>
              <input
                className={inputClass}
                type="datetime-local"
                value={form.validTo}
                onChange={(event) => setForm((current) => ({ ...current, validTo: event.target.value }))}
              />
            </Field>
            <Field label={t('admin.partner.partners.territory.remark', { defaultValue: 'Remark' })}>
              <input
                className={inputClass}
                value={form.remark}
                onChange={(event) => setForm((current) => ({ ...current, remark: event.target.value }))}
              />
            </Field>
            {editing ? (
              <Field label={t('admin.partner.partners.territory.status', { defaultValue: 'Status' })}>
                <select
                  className={inputClass}
                  value={form.status}
                  onChange={(event) => setForm((current) => ({ ...current, status: event.target.value as 'ACTIVE' | 'DISABLED' }))}
                >
                  <option value="ACTIVE">ACTIVE</option>
                  <option value="DISABLED">DISABLED</option>
                </select>
              </Field>
            ) : null}
          </div>
          <div className="flex items-center justify-end gap-2">
            <button type="button" className={secondaryButtonClass} onClick={closeForm} disabled={busy}>
              <X className="h-4 w-4" />
              {t('admin.partner.partners.territory.cancel', { defaultValue: 'Cancel' })}
            </button>
            <button type="submit" className={primaryButtonClass} disabled={busy}>
              {busy
                ? t('admin.partner.partners.territory.saving', { defaultValue: 'Saving…' })
                : t('admin.partner.partners.territory.save', { defaultValue: 'Save' })}
            </button>
          </div>
        </form>
      ) : null}

      {loading ? (
        <p className="py-4 text-center text-sm text-slate-500">
          {t('admin.partner.partners.territory.loading', { defaultValue: 'Loading territory authorizations…' })}
        </p>
      ) : items.length === 0 ? (
        <p className="py-4 text-center text-sm text-slate-500">
          {t('admin.partner.partners.territory.empty', { defaultValue: 'No territory authorization yet.' })}
        </p>
      ) : (
        <div className="grid gap-2">
          {items.map((item) => (
            <div
              className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-slate-200 px-3 py-2 text-sm dark:border-white/10"
              key={item.id}
            >
              <div className="min-w-0">
                <div className="flex items-center gap-2">
                  <MapPinned className="h-4 w-4 text-slate-400" />
                  <span className="font-medium text-slate-800 dark:text-slate-200">{territoryLabel(item, t)}</span>
                  <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] font-medium text-slate-600 dark:bg-white/10 dark:text-slate-300">
                    {item.level}
                  </span>
                  {item.exclusive ? (
                    <span className="rounded-full bg-indigo-50 px-2 py-0.5 text-[10px] font-medium text-indigo-700 dark:bg-indigo-500/10 dark:text-indigo-300">
                      {t('admin.partner.partners.territory.exclusiveBadge', { defaultValue: 'Exclusive' })}
                    </span>
                  ) : null}
                  {item.status !== 'ACTIVE' ? (
                    <span className="rounded-full bg-amber-50 px-2 py-0.5 text-[10px] font-medium text-amber-700 dark:bg-amber-500/10 dark:text-amber-300">
                      {item.status}
                    </span>
                  ) : null}
                </div>
                <div className="mt-1 text-xs text-slate-500">
                  {formatDateTime(item.validFrom)} – {item.validTo ? formatDateTime(item.validTo) : t('admin.partner.partners.territory.openEnded', { defaultValue: 'open-ended' })}
                  {item.remark ? ` · ${item.remark}` : ''}
                </div>
              </div>
              <div className="flex items-center gap-1">
                <button
                  type="button"
                  className="rounded-md p-1.5 text-slate-500 hover:bg-slate-100 hover:text-slate-800 dark:hover:bg-white/10"
                  title={t('admin.partner.partners.territory.edit', { defaultValue: 'Edit' })}
                  onClick={() => openEdit(item)}
                  disabled={busy}
                >
                  <Pencil className="h-4 w-4" />
                </button>
                {item.status === 'ACTIVE' ? (
                  <button
                    type="button"
                    className="rounded-md p-1.5 text-amber-600 hover:bg-amber-50 dark:hover:bg-amber-500/10"
                    title={t('admin.partner.partners.territory.disable', { defaultValue: 'Disable' })}
                    onClick={() => void disable(item)}
                    disabled={busy}
                  >
                    <Ban className="h-4 w-4" />
                  </button>
                ) : null}
                <button
                  type="button"
                  className="rounded-md p-1.5 text-red-600 hover:bg-red-50 dark:hover:bg-red-500/10"
                  title={t('admin.partner.partners.territory.revoke', { defaultValue: 'Revoke' })}
                  onClick={() => setDeleteTarget(item)}
                  disabled={busy}
                >
                  <Trash2 className="h-4 w-4" />
                </button>
                <button
                  type="button"
                  className="rounded-md p-1.5 text-slate-400 hover:bg-slate-100 hover:text-slate-700 dark:hover:bg-white/10"
                  title={t('admin.partner.partners.territory.refresh', { defaultValue: 'Refresh' })}
                  onClick={() => void load()}
                  disabled={busy}
                >
                  <RefreshCw className="h-4 w-4" />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

      {deleteTarget ? (
        <ConfirmDialog
          title={t('admin.partner.partners.territory.revokeTitle', { defaultValue: 'Revoke territory' })}
          description={t('admin.partner.partners.territory.revokeDescription', {
            defaultValue: 'Revoke {{name}}? The authorization is soft-deleted and kept for audit.',
            name: territoryLabel(deleteTarget, t),
          })}
          confirmLabel={t('admin.partner.partners.territory.revoke', { defaultValue: 'Revoke' })}
          isBusy={busy}
          onCancel={() => setDeleteTarget(null)}
          onConfirm={() => void remove()}
        />
      ) : null}
    </Section>
  );
}
