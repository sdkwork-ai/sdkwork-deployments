import { backendApiPath } from './paths';
import type { ApiRequestOptions, HttpClient } from '../http/client';

import type { SdkWorkPageData, UpdateAppSummaryResponse, UpdateArchitecture, UpdatePlatform, UpdateReleasePublishRequest, UpdateReleaseResponse, UpdateReleaseRollbackRequest, UpdateRolloutRequest, UpdateTargetResponse, UpdateTargetUpsertRequest } from '../types';


export interface UpdateTargetsAppsUpdateTargetsRolloutPublishParams {
  idempotencyKey: string;
}

export class UpdateTargetsAppsUpdateTargetsRolloutApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Change rollout percentage or state without publishing a version */
  async publish(appId: string, platform: UpdatePlatform, architecture: UpdateArchitecture, body: UpdateRolloutRequest, params: UpdateTargetsAppsUpdateTargetsRolloutPublishParams, requestOptions?: ApiRequestOptions): Promise<UpdateTargetResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<UpdateTargetResponse>(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets/${serializePathParameter(platform, { name: 'platform', style: 'simple', explode: false })}/${serializePathParameter(architecture, { name: 'architecture', style: 'simple', explode: false })}/rollout/publish`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'data' });
  }
}

export class UpdateTargetsAppsUpdateTargetsSummaryApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Per-platform update rollup rendered on the application list row */
  async retrieve(appId: string, requestOptions?: ApiRequestOptions): Promise<UpdateAppSummaryResponse> {
    return this.client.request<UpdateAppSummaryResponse>(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets/summary`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'data' });
  }
}

export interface UpdateTargetsAppsUpdateTargetReleasesListParams {
  page?: number;
  pageSize?: number;
}

export interface UpdateTargetsAppsUpdateTargetReleasesPublishParams {
  idempotencyKey: string;
}

export interface UpdateTargetsAppsUpdateTargetReleasesRollbackParams {
  idempotencyKey: string;
}

export class UpdateTargetsAppsUpdateTargetReleasesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List one target's release history, newest first */
  async list(appId: string, platform: UpdatePlatform, architecture: UpdateArchitecture, params?: UpdateTargetsAppsUpdateTargetReleasesListParams, requestOptions?: ApiRequestOptions): Promise<SdkWorkPageData & { items?: UpdateReleaseResponse[]; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<SdkWorkPageData & { items?: UpdateReleaseResponse[]; }>(appendQueryString(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets/${serializePathParameter(platform, { name: 'platform', style: 'simple', explode: false })}/${serializePathParameter(architecture, { name: 'architecture', style: 'simple', explode: false })}/releases`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Publish one version on the target's current or stated channel */
  async publish(appId: string, platform: UpdatePlatform, architecture: UpdateArchitecture, body: UpdateReleasePublishRequest, params: UpdateTargetsAppsUpdateTargetReleasesPublishParams, requestOptions?: ApiRequestOptions): Promise<UpdateReleaseResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<UpdateReleaseResponse>(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets/${serializePathParameter(platform, { name: 'platform', style: 'simple', explode: false })}/${serializePathParameter(architecture, { name: 'architecture', style: 'simple', explode: false })}/releases/publish`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'data' });
  }

/** Roll one target back to an earlier published version */
  async rollback(appId: string, platform: UpdatePlatform, architecture: UpdateArchitecture, version: string, body: UpdateReleaseRollbackRequest, params: UpdateTargetsAppsUpdateTargetReleasesRollbackParams, requestOptions?: ApiRequestOptions): Promise<UpdateReleaseResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<UpdateReleaseResponse>(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets/${serializePathParameter(platform, { name: 'platform', style: 'simple', explode: false })}/${serializePathParameter(architecture, { name: 'architecture', style: 'simple', explode: false })}/releases/${serializePathParameter(version, { name: 'version', style: 'simple', explode: false })}/rollback`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'data' });
  }
}

export interface UpdateTargetsAppsUpdateTargetListParams {
  platform?: UpdatePlatform;
  page?: number;
  pageSize?: number;
}

export interface UpdateTargetsAppsUpdateTargetUpdateParams {
  idempotencyKey: string;
}

export class UpdateTargetsAppsUpdateTargetApi {
  private client: HttpClient;
  public readonly releases: UpdateTargetsAppsUpdateTargetReleasesApi;

  constructor(client: HttpClient) {
    this.client = client;
    this.releases = new UpdateTargetsAppsUpdateTargetReleasesApi(client);
  }


/** List one application's update targets */
  async list(appId: string, params?: UpdateTargetsAppsUpdateTargetListParams, requestOptions?: ApiRequestOptions): Promise<SdkWorkPageData & { items?: UpdateTargetResponse[]; }> {
    const query = buildQueryString([
      { name: 'platform', value: params?.platform, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<SdkWorkPageData & { items?: UpdateTargetResponse[]; }>(appendQueryString(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Read one update target */
  async retrieve(appId: string, platform: UpdatePlatform, architecture: UpdateArchitecture, requestOptions?: ApiRequestOptions): Promise<UpdateTargetResponse> {
    return this.client.request<UpdateTargetResponse>(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets/${serializePathParameter(platform, { name: 'platform', style: 'simple', explode: false })}/${serializePathParameter(architecture, { name: 'architecture', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'data' });
  }

/** Create the target when absent and patch the supplied fields otherwise */
  async update(appId: string, platform: UpdatePlatform, architecture: UpdateArchitecture, body: UpdateTargetUpsertRequest, params: UpdateTargetsAppsUpdateTargetUpdateParams, requestOptions?: ApiRequestOptions): Promise<UpdateTargetResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<UpdateTargetResponse>(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets/${serializePathParameter(platform, { name: 'platform', style: 'simple', explode: false })}/${serializePathParameter(architecture, { name: 'architecture', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'data' });
  }

/** Delete one update target */
  async delete(appId: string, platform: UpdatePlatform, architecture: UpdateArchitecture, requestOptions?: ApiRequestOptions): Promise<void> {
    return this.client.request<void>(backendApiPath(`/apps/${serializePathParameter(appId, { name: 'appId', style: 'simple', explode: false })}/update_targets/${serializePathParameter(platform, { name: 'platform', style: 'simple', explode: false })}/${serializePathParameter(architecture, { name: 'architecture', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any });
  }
}

export class UpdateTargetsAppsApi {
  public readonly updateTarget: UpdateTargetsAppsUpdateTargetApi;
  public readonly updateTargetsSummary: UpdateTargetsAppsUpdateTargetsSummaryApi;
  public readonly updateTargetsRollout: UpdateTargetsAppsUpdateTargetsRolloutApi;

  constructor(client: HttpClient) {
    this.updateTarget = new UpdateTargetsAppsUpdateTargetApi(client);
    this.updateTargetsSummary = new UpdateTargetsAppsUpdateTargetsSummaryApi(client);
    this.updateTargetsRollout = new UpdateTargetsAppsUpdateTargetsRolloutApi(client);
  }

}

export class UpdateTargetsApi {
  public readonly apps: UpdateTargetsAppsApi;

  constructor(client: HttpClient) {
    this.apps = new UpdateTargetsAppsApi(client);
  }

}

export function createUpdateTargetsApi(client: HttpClient): UpdateTargetsApi {
  return new UpdateTargetsApi(client);
}

function appendQueryString(path: string, rawQueryString: string): string {
  const query = rawQueryString.replace(/^\?+/, '');
  if (!query) {
    return path;
  }
  return path.includes('?') ? `${path}&${query}` : `${path}?${query}`;
}

interface PathParameterSpec {
  name: string;
  style: string;
  explode: boolean;
}

function serializePathParameter(value: unknown, spec: PathParameterSpec): string {
  if (value === undefined || value === null) {
    return '';
  }

  const style = spec.style || 'simple';
  if (Array.isArray(value)) {
    return serializePathArray(spec.name, value, style, spec.explode);
  }
  if (typeof value === 'object') {
    return serializePathObject(spec.name, value as Record<string, unknown>, style, spec.explode);
  }
  return pathPrefix(spec.name, style, false) + encodePathValue(serializePathPrimitive(value));
}

function serializePathArray(name: string, values: unknown[], style: string, explode: boolean): string {
  const serialized = values
    .filter((item) => item !== undefined && item !== null)
    .map((item) => encodePathValue(serializePathPrimitive(item)));
  if (serialized.length === 0) {
    return pathPrefix(name, style, false);
  }
  if (style === 'matrix') {
    return explode
      ? serialized.map((item) => `;${name}=${item}`).join('')
      : `;${name}=${serialized.join(',')}`;
  }
  return pathPrefix(name, style, false) + serialized.join(explode ? '.' : ',');
}

function serializePathObject(name: string, value: Record<string, unknown>, style: string, explode: boolean): string {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return pathPrefix(name, style, true);
  }
  if (style === 'matrix') {
    return explode
      ? entries.map(([key, entryValue]) => `;${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join('')
      : `;${name}=${entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',')}`;
  }
  const serialized = explode
    ? entries.map(([key, entryValue]) => `${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join(style === 'label' ? '.' : ',')
    : entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',');
  return pathPrefix(name, style, true) + serialized;
}

function pathPrefix(name: string, style: string, _objectValue: boolean): string {
  if (style === 'label') return '.';
  if (style === 'matrix') return `;${name}`;
  return '';
}

function encodePathValue(value: string): string {
  return encodeURIComponent(value);
}

function serializePathPrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}
interface QueryParameterSpec {
  name: string;
  value: unknown;
  style: string;
  explode: boolean;
  allowReserved: boolean;
  contentType?: string;
}

function buildQueryString(parameters: QueryParameterSpec[]): string {
  const pairs: string[] = [];
  for (const parameter of parameters) {
    appendSerializedParameter(pairs, parameter);
  }
  return pairs.join('&');
}

function appendSerializedParameter(pairs: string[], parameter: QueryParameterSpec): void {
  if (parameter.value === undefined || parameter.value === null) {
    return;
  }

  if (parameter.contentType) {
    pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(JSON.stringify(parameter.value), parameter.allowReserved)}`);
    return;
  }

  const style = parameter.style || 'form';
  if (style === 'deepObject') {
    appendDeepObjectParameter(pairs, parameter.name, parameter.value, parameter.allowReserved);
    return;
  }

  if (Array.isArray(parameter.value)) {
    appendArrayParameter(pairs, parameter.name, parameter.value, style, parameter.explode, parameter.allowReserved);
    return;
  }

  if (typeof parameter.value === 'object') {
    appendObjectParameter(pairs, parameter.name, parameter.value as Record<string, unknown>, style, parameter.explode, parameter.allowReserved);
    return;
  }

  pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(serializePrimitive(parameter.value), parameter.allowReserved)}`);
}

function appendArrayParameter(
  pairs: string[],
  name: string,
  value: unknown[],
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const values = value
    .filter((item) => item !== undefined && item !== null)
    .map((item) => serializePrimitive(item));
  if (values.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const item of values) {
      pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(item, allowReserved)}`);
    }
    return;
  }

  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(values.join(','), allowReserved)}`);
}

function appendObjectParameter(
  pairs: string[],
  name: string,
  value: Record<string, unknown>,
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const [key, entryValue] of entries) {
      pairs.push(`${encodeQueryComponent(key)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
    }
    return;
  }

  const serialized = entries.flatMap(([key, entryValue]) => [key, serializePrimitive(entryValue)]).join(',');
  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serialized, allowReserved)}`);
}

function appendDeepObjectParameter(
  pairs: string[],
  name: string,
  value: unknown,
  allowReserved: boolean,
): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serializePrimitive(value), allowReserved)}`);
    return;
  }

  for (const [key, entryValue] of Object.entries(value as Record<string, unknown>)) {
    if (entryValue === undefined || entryValue === null) {
      continue;
    }
    pairs.push(`${encodeQueryComponent(`${name}[${key}]`)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
  }
}

function serializePrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}

function encodeQueryComponent(value: string): string {
  return encodeURIComponent(value);
}

function encodeQueryValue(value: string, allowReserved: boolean): string {
  const encoded = encodeURIComponent(value);
  if (!allowReserved) {
    return encoded;
  }
  return encoded.replace(/%3A/gi, ':')
    .replace(/%2F/gi, '/')
    .replace(/%3F/gi, '?')
    .replace(/%23/gi, '#')
    .replace(/%5B/gi, '[')
    .replace(/%5D/gi, ']')
    .replace(/%40/gi, '@')
    .replace(/%21/gi, '!')
    .replace(/%24/gi, '$')
    .replace(/%26/gi, '&')
    .replace(/%27/gi, "'")
    .replace(/%28/gi, '(')
    .replace(/%29/gi, ')')
    .replace(/%2A/gi, '*')
    .replace(/%2B/gi, '+')
    .replace(/%2C/gi, ',')
    .replace(/%3B/gi, ';')
    .replace(/%3D/gi, '=');
}
function buildRequestHeaders(
  headers: Record<string, HeaderParameterSpec | undefined>,
  cookies: Record<string, HeaderParameterSpec | undefined> = {},
): Record<string, string> | undefined {
  const requestHeaders: Record<string, string> = {};

  for (const [name, parameter] of Object.entries(headers)) {
    const serialized = serializeParameterValue(parameter);
    if (serialized !== undefined) {
      requestHeaders[name] = serialized;
    }
  }

  const cookieHeader = buildCookieHeader(cookies);
  if (cookieHeader) {
    requestHeaders.Cookie = requestHeaders.Cookie
      ? `${requestHeaders.Cookie}; ${cookieHeader}`
      : cookieHeader;
  }

  return Object.keys(requestHeaders).length > 0 ? requestHeaders : undefined;
}

interface HeaderParameterSpec {
  value: unknown;
  style: string;
  explode: boolean;
  contentType?: string;
}

function buildCookieHeader(cookies: Record<string, HeaderParameterSpec | undefined>): string | undefined {
  const pairs: string[] = [];
  for (const [name, parameter] of Object.entries(cookies)) {
    const serialized = serializeParameterValue(parameter);
    if (serialized !== undefined) {
      pairs.push(`${encodeURIComponent(name)}=${encodeURIComponent(serialized)}`);
    }
  }
  return pairs.length > 0 ? pairs.join('; ') : undefined;
}

function serializeParameterValue(parameter: HeaderParameterSpec | undefined): string | undefined {
  const value = parameter?.value;
  if (value === undefined || value === null) {
    return undefined;
  }
  if (parameter?.contentType) {
    return JSON.stringify(value);
  }
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (Array.isArray(value)) {
    return value.map((item) => serializeHeaderPrimitive(item)).join(',');
  }
  if (typeof value === 'object' && value !== null) {
    return serializeHeaderObject(value as Record<string, unknown>, parameter?.explode === true);
  }
  return serializeHeaderPrimitive(value);
}

function serializeHeaderObject(value: Record<string, unknown>, explode: boolean): string {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (explode) {
    return entries.map(([key, entryValue]) => `${key}=${serializeHeaderPrimitive(entryValue)}`).join(',');
  }
  return entries.flatMap(([key, entryValue]) => [key, serializeHeaderPrimitive(entryValue)]).join(',');
}

function serializeHeaderPrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  return String(value);
}
