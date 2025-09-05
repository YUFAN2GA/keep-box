import React from 'react';
import { useTranslation } from 'react-i18next';
import { FileItem } from '../types/FileItem';
import './FileDisplay.css';

interface FileDisplayProps {
  files: FileItem[];
  onEdit: (file: FileItem) => void;
  onDelete: (fileId: string) => void;
  copiedUrl: string | null;
  onCopyUrl: (url: string) => void;
}

const FileDisplay: React.FC<FileDisplayProps> = ({ files, onEdit, onDelete, copiedUrl, onCopyUrl }) => {
  const { t } = useTranslation();
  
  const displayFiles = files.filter(file => {
    // 过滤掉元数据文件
    if (file.name.endsWith('.metadata')) return false;
    
    // 过滤掉粘贴的文本文件（有特殊后缀.sticky）
    if (file.name.endsWith('.sticky') || file.name.includes('paste.txt')) return false;
    
    // 显示所有其他文件（包括上传的文本文件）
    return true;
  });
  
  // 按日期分组文件
  const groupFilesByDate = (files: FileItem[]) => {
    const groups: Record<string, FileItem[]> = {};
    
    files.forEach(file => {
      const date = new Date(file.createdAt);
      const today = new Date();
      const yesterday = new Date(today);
      yesterday.setDate(today.getDate() - 1);
      
      let groupKey: string;
      if (date.toDateString() === today.toDateString()) {
        groupKey = '今天';
      } else if (date.toDateString() === yesterday.toDateString()) {
        groupKey = '昨天';
      } else {
        const diffTime = today.getTime() - date.getTime();
        const diffDays = Math.floor(diffTime / (1000 * 60 * 60 * 24));
        if (diffDays < 7) {
          groupKey = `${diffDays}天前`;
        } else {
          groupKey = date.toLocaleDateString('zh-CN');
        }
      }
      
      if (!groups[groupKey]) {
        groups[groupKey] = [];
      }
      groups[groupKey].push(file);
    });
    
    // 按类型排序每组内的文件
    Object.keys(groups).forEach(key => {
      groups[key].sort((a, b) => {
        if (a.type !== b.type) {
          const typeOrder = ['image', 'pdf', 'ppt', 'other'];
          return typeOrder.indexOf(a.type) - typeOrder.indexOf(b.type);
        }
        return a.name.localeCompare(b.name);
      });
    });
    
    return groups;
  };
  
  const groupedFiles = groupFilesByDate(displayFiles);


  const getFileIcon = (type: string): string => {
    switch (type) {
      case 'image': return '🖼️';
      case 'pdf': return '📊';
      case 'ppt': return '📽️';
      default: return '📎';
    }
  };

  if (displayFiles.length === 0) {
    return (
      <div className="file-display-empty">
        <div className="empty-icon">📁</div>
        <p>{t('fileDisplay.empty')}</p>
      </div>
    );
  }

  return (
    <div className="file-display">
      <h3 className="file-display-title">📁 {t('fileDisplay.title')}</h3>
      {Object.entries(groupedFiles).map(([dateGroup, groupFiles]) => (
        <div key={dateGroup} className="file-group">
          <h4 className="file-group-title">{dateGroup}</h4>
          <div className="file-display-grid">
            {groupFiles.map((file) => (
          <div key={file.id} className="file-card">
            <div className="file-card-header">
              <button 
                className="delete-btn"
                onClick={() => onDelete(file.id)}
                title={t('fileGrid.delete')}
              >
                ×
              </button>
            </div>
            
            <div className="file-icon">
              {file.type === 'image' ? (
                <img 
                  src={file.url} 
                  alt={file.name} 
                  className="thumbnail"
                  onError={(e) => {
                    const target = e.target as HTMLImageElement;
                    target.style.display = 'none';
                    const fallback = document.createElement('div');
                    fallback.className = 'image-fallback';
                    fallback.innerHTML = '🖼️<br>预览不可用';
                    target.parentElement?.appendChild(fallback);
                  }}
                />
              ) : file.type === 'pdf' ? (
                <div className="document-preview-container">
                  <div className="document-preview-icon">📊</div>
                  <div>PDF</div>
                </div>
              ) : file.type === 'ppt' ? (
                <div className="document-preview-container">
                  <div className="document-preview-icon">📽️</div>
                  <div>PPT</div>
                </div>
              ) : (
                <span className="icon">{getFileIcon(file.type)}</span>
              )}
            </div>
            
            <div className="file-info">
              <div className="file-name" title={file.originalName || file.name}>
                {file.originalName || file.name}
              </div>
            </div>
            
            <div className="file-actions">
              <button 
                className="action-btn"
                onClick={() => onEdit(file)}
                title={t('fileGrid.edit')}
              >
                ✏️
              </button>
              
              <button 
                className="action-btn"
                onClick={() => onCopyUrl(file.shortUrl)}
                title="Copy link"
              >
                {copiedUrl === file.shortUrl ? '✅' : '🔗'}
              </button>
            </div>
          </div>
            ))}
          </div>
        </div>
      ))}
    </div>
  );
};

export default FileDisplay;