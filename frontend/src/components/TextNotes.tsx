import React, { useState, useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import { FileItem } from '../types/FileItem';
import './TextNotes.css';

interface TextNotesProps {
  files: FileItem[];
  onDelete: (fileId: string) => void;
  copiedUrl: string | null;
  onCopyUrl: (url: string) => void;
}

const TextNotes: React.FC<TextNotesProps> = ({ files, onDelete, copiedUrl, onCopyUrl }) => {
  const { t } = useTranslation();
  const [expandedNote, setExpandedNote] = useState<string | null>(null);
  const [textContents, setTextContents] = useState<Record<string, string>>({});
  const [editingNote, setEditingNote] = useState<string | null>(null);
  const [editContent, setEditContent] = useState<string>('');
  
  // 只显示粘贴的文本（特殊后缀.sticky）
  const textFiles = files.filter(file => {
    return file.name.endsWith('.sticky') || file.name.includes('paste.txt');
  });

  // 获取文本文件内容
  useEffect(() => {
    const fetchTextContent = async (file: FileItem) => {
      try {
        const response = await fetch(file.url, {
          headers: {
            'Authorization': 'dev-token-123'
          }
        });
        if (response.ok) {
          const content = await response.text();
          setTextContents(prev => ({
            ...prev,
            [file.id]: content.substring(0, 500) // 限制预览长度
          }));
        }
      } catch (error) {
        console.error('Failed to fetch text content:', error);
        setTextContents(prev => ({
          ...prev,
          [file.id]: 'Failed to load content'
        }));
      }
    };

    textFiles.forEach(file => {
      if (!textContents[file.id]) {
        fetchTextContent(file);
      }
    });
  }, [textFiles, textContents]);

  const formatDate = (dateString: string): string => {
    const date = new Date(dateString);
    const now = new Date();
    const diff = now.getTime() - date.getTime();
    const days = Math.floor(diff / (1000 * 60 * 60 * 24));
    
    if (days === 0) return '今天';
    if (days === 1) return '昨天';
    if (days < 7) return `${days}天前`;
    return date.toLocaleDateString('zh-CN');
  };

  const formatFileSize = (bytes: number): string => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
  };


  if (textFiles.length === 0) {
    return (
      <div className="text-notes-empty">
        <div className="empty-icon">📝</div>
        <p>{t('textNotes.empty')}</p>
      </div>
    );
  }

  return (
    <div className="text-notes">
      <h3 className="text-notes-title">📝 {t('textNotes.title')}</h3>
      <div className="text-notes-grid">
        {textFiles.map((file) => (
          <div key={file.id} className="sticky-note">
            <div className="sticky-note-header">
              <button
                className="sticky-note-delete"
                onClick={() => onDelete(file.id)}
                title={t('fileGrid.delete')}
              >
                ×
              </button>
            </div>
            
            <div className="sticky-note-content">
              {editingNote === file.id ? (
                <textarea
                  className="sticky-note-edit"
                  value={editContent}
                  onChange={(e) => setEditContent(e.target.value)}
                  onBlur={() => {
                    setEditingNote(null);
                    // TODO: 保存编辑的内容到服务器
                  }}
                  onKeyDown={(e) => {
                    if (e.key === 'Escape') {
                      setEditingNote(null);
                    }
                  }}
                  autoFocus
                />
              ) : (
                <div 
                  className={`sticky-note-text ${expandedNote === file.id ? 'expanded' : ''}`}
                  onClick={() => {
                    if (textContents[file.id]) {
                      setEditingNote(file.id);
                      setEditContent(textContents[file.id]);
                    } else {
                      setExpandedNote(expandedNote === file.id ? null : file.id);
                    }
                  }}
                >
                  <div className="text-preview">
                    {textContents[file.id] ? (
                      expandedNote === file.id ? 
                        textContents[file.id] : 
                        textContents[file.id].substring(0, 120) + (textContents[file.id].length > 120 ? '...' : '')
                    ) : (
                      <div className="loading-text">Loading content...</div>
                    )}
                  </div>
                </div>
              )}
            </div>
            
            <div className="sticky-note-footer">
              <div className="sticky-note-meta">
                <span className="file-date">{formatDate(file.createdAt)}</span>
              </div>
              <button
                className="copy-url-btn"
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
  );
};

export default TextNotes;