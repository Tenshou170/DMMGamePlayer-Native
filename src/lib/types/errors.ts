export type ApiErrorKind =
  | "notLoggedIn"
  | "authExpired"
  | "maintenance"
  | "clientVersionOutdated"
  | "resultCode"
  | "http"
  | "transport"
  | "decode";

/** Mirrors `ApiError` in src-tauri/src/api_error.rs (serde tag = "kind"). */

/** Mirrors `ApiError` in src-tauri/src/api_error.rs (serde tag = "kind"). */
export interface ApiError {
  kind: ApiErrorKind;
  endpoint: string;
  code?: number;
  status?: number;
  message?: string;
}
