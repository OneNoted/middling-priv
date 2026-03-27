export interface ApiResponse<T> {
  data: T;
  meta?: {
    timestamp: number;
    page?: number;
    pageSize?: number;
    totalCount?: number;
  };
}

export interface ApiError {
  error: {
    code: string;
    message: string;
  };
}
