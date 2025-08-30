export interface FileItem {
  id: string;
  name: string;
  originalName?: string;
  type: 'text' | 'image' | 'pdf' | 'markdown' | 'ppt' | 'other';
  size: number;
  url: string;
  shortUrl: string;
  thumbnail?: string;
  summary?: string;
  createdAt: string;
  views: number;
}