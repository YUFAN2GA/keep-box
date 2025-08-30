import React, { useState, useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import { FileItem } from '../types/FileItem';
import TextNotes from './TextNotes';
import FileDisplay from './FileDisplay';
import './FileGrid.css';

// API 返回的数据格式
interface ApiFileItem {
  file_name: string;
  file_size: number;
  creation_date_utc: string | null;
  expires_at_utc: string | null;
}

interface FileGridProps {
  onEdit: (file: FileItem) => void;
  onDelete: (fileId: string) => void;
  refreshTrigger?: number;
}

const FileGrid: React.FC<FileGridProps> = ({ onEdit, onDelete, refreshTrigger }) => {
  const { t } = useTranslation();
  const [files, setFiles] = useState<FileItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [copiedUrl, setCopiedUrl] = useState<string | null>(null);

  useEffect(() => {
    fetchFiles();
  }, [refreshTrigger]);

  const fetchFiles = async () => {
    try {
      // 使用原始的 rustypaste API
      const response = await fetch('/list', {
        headers: {
          'Authorization': 'dev-token-123'
        }
      });
      if (response.ok) {
        const apiData: ApiFileItem[] = await response.json();
        // 转换数据格式
        const convertedFiles: FileItem[] = apiData.map((item, index) => {
          const extension = item.file_name.split('.').pop()?.toLowerCase() || 'txt';
          let fileType: 'text' | 'image' | 'pdf' | 'markdown' | 'ppt' | 'other' = 'other';
          
          switch (extension) {
            case 'md':
            case 'markdown':
              fileType = 'markdown';
              break;
            case 'txt':
            case 'text':
            case 'log':
              fileType = 'text';
              break;
            case 'jpg':
            case 'jpeg':
            case 'png':
            case 'gif':
            case 'webp':
            case 'svg':
              fileType = 'image';
              break;
            case 'pdf':
              fileType = 'pdf';
              break;
            case 'ppt':
            case 'pptx':
            case 'pps':
            case 'ppsx':
              fileType = 'ppt';
              break;
          }
          
          return {
            id: item.file_name,
            name: item.file_name,
            originalName: item.file_name,
            type: fileType,
            size: item.file_size,
            url: `/${item.file_name}`,
            shortUrl: `localhost:8000/${item.file_name}`,
            createdAt: item.creation_date_utc || new Date().toISOString(),
            views: 0 // API 不返回访问次数
          };
        });
        setFiles(convertedFiles);
      }
    } catch (error) {
      console.error('Failed to fetch files:', error);
      setFiles([]);
    } finally {
      setLoading(false);
    }
  };

  const copyToClipboard = async (url: string) => {
    try {
      await navigator.clipboard.writeText(url);
      setCopiedUrl(url);
      setTimeout(() => setCopiedUrl(null), 2000);
    } catch (err) {
      console.error('Failed to copy URL:', err);
    }
  };

  if (loading) {
    return (
      <div className="file-grid-loading">
        <div className="loading-spinner"></div>
        <p>{t('fileGrid.loading')}</p>
      </div>
    );
  }

  if (files.length === 0) {
    return (
      <div className="file-grid-empty">
        <div className="empty-icon">📁</div>
        <h3>{t('fileGrid.empty')}</h3>
        <p>{t('upload.dragDropText')}</p>
      </div>
    );
  }

  return (
    <div className="file-grid">
      <TextNotes 
        files={files}
        onDelete={onDelete}
        copiedUrl={copiedUrl}
        onCopyUrl={copyToClipboard}
      />
      
      <FileDisplay 
        files={files}
        onEdit={onEdit}
        onDelete={onDelete}
        copiedUrl={copiedUrl}
        onCopyUrl={copyToClipboard}
      />
    </div>
  );
};

export default FileGrid;