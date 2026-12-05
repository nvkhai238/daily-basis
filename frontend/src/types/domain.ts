export interface User {
  id: string;
  email: string;
  displayName: string;
  avatarInitial: string;
}

export interface AuthResponse {
  user: User;
  token: string;
}

export interface ApiErrorBody {
  error: { code: string; message: string };
}
