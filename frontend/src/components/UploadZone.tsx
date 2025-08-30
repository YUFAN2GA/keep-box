import React, { useState, useRef, useCallback } from 'react';
import { useTranslation } from 'react-i18next';
import './UploadZone.css';

interface UploadZoneProps {
  onFileUpload: (files: File[]) => void;
  onTextUpload: (text: string) => void;
}

const UploadZone: React.FC<UploadZoneProps> = ({ onFileUpload, onTextUpload }) => {
  const { t } = useTranslation();
  const [isDragOver, setIsDragOver] = useState(false);
  const [isUploading, setIsUploading] = useState(false);
  const [activeTab, setActiveTab] = useState<'file' | 'text'>('file');
  const [text, setText] = useState('');
  const fileInputRef = useRef<HTMLInputElement>(null);
  const dragCounterRef = useRef(0);

  const handleDragEnter = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    dragCounterRef.current++;
    
    if (e.dataTransfer?.items && e.dataTransfer.items.length > 0) {
      setIsDragOver(true);
    }
  }, []);

  const handleDragLeave = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    dragCounterRef.current--;
    
    if (dragCounterRef.current === 0) {
      setIsDragOver(false);
    }
  }, []);

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
  }, []);

  const handleFileUpload = async (files: File[]) => {
    if (files.length === 0) return;
    
    setIsUploading(true);
    try {
      await onFileUpload(files);
    } catch (error) {
      console.error('Upload failed:', error);
    } finally {
      setIsUploading(false);
    }
  };

  const handleDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    
    setIsDragOver(false);
    dragCounterRef.current = 0;
    
    if (e.dataTransfer?.files && e.dataTransfer.files.length > 0) {
      const files = Array.from(e.dataTransfer.files);
      handleFileUpload(files);
    }
  }, [handleFileUpload]);

  const handleTextUpload = async () => {
    if (!text.trim()) return;
    
    setIsUploading(true);
    try {
      await onTextUpload(text.trim());
      setText('');
    } catch (error) {
      console.error('Text upload failed:', error);
    } finally {
      setIsUploading(false);
    }
  };

  const handleFileSelect = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files.length > 0) {
      const files = Array.from(e.target.files);
      handleFileUpload(files);
    }
  };

  const handlePaste = (e: React.ClipboardEvent) => {
    const items = e.clipboardData?.items;
    if (items) {
      const files: File[] = [];
      let hasText = false;
      
      Array.from(items).forEach(item => {
        if (item.kind === 'file') {
          const file = item.getAsFile();
          if (file) files.push(file);
        } else if (item.kind === 'string' && item.type === 'text/plain') {
          hasText = true;
        }
      });
      
      if (files.length > 0) {
        e.preventDefault();
        handleFileUpload(files);
      } else if (hasText && activeTab === 'text') {
        // Let the default paste behavior happen for text
      }
    }
  };

  return (
    <div 
      className={`upload-zone ${isDragOver ? 'drag-over' : ''} ${isUploading ? 'uploading' : ''}`}
      onDragEnter={handleDragEnter}
      onDragLeave={handleDragLeave}
      onDragOver={handleDragOver}
      onDrop={handleDrop}
      onPaste={handlePaste}
    >
      <div className="upload-zone-content">
        <div className="upload-tabs">
          <button
            className={`tab-btn ${activeTab === 'file' ? 'active' : ''}`}
            onClick={() => setActiveTab('file')}
          >
            📁 File Upload
          </button>
          <button
            className={`tab-btn ${activeTab === 'text' ? 'active' : ''}`}
            onClick={() => setActiveTab('text')}
          >
            📝 Text Paste
          </button>
        </div>

        {activeTab === 'file' ? (
          <div className="file-upload-section">
            <div className="upload-icon">
              {isUploading ? (
                <div className="upload-spinner"></div>
              ) : (
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                  <polyline points="7,10 12,15 17,10" />
                  <line x1="12" y1="15" x2="12" y2="3" />
                </svg>
              )}
            </div>
            
            <h3>{isUploading ? 'Uploading...' : t('upload.dragDropText')}</h3>
            <p>{t('upload.supportedFormats')}</p>
            
            <button
              className="upload-btn"
              onClick={() => fileInputRef.current?.click()}
              disabled={isUploading}
            >
              {t('upload.uploadButton')}
            </button>
            
            <input
              ref={fileInputRef}
              type="file"
              multiple
              onChange={handleFileSelect}
              className="file-input"
              accept="image/*,.pdf,.txt,.md,.doc,.docx,.json,.csv,.js,.ts,.jsx,.tsx,.html,.css,.py,.java,.cpp,.c,.h,.xml,.yaml,.yml"
            />
          </div>
        ) : (
          <div className="text-upload-section">
            <div className="text-icon">📝</div>
            <h3>Paste or Input Text</h3>
            <p>Support Markdown, code, plain text, etc.</p>
            
            <textarea
              value={text}
              onChange={(e) => setText(e.target.value)}
              placeholder={t('upload.textPlaceholder')}
              className="text-input"
              rows={8}
              disabled={isUploading}
            />
            
            <button
              className="upload-btn"
              onClick={handleTextUpload}
              disabled={!text.trim() || isUploading}
            >
              {isUploading ? 'Creating...' : 'Create Paste'}
            </button>
          </div>
        )}
        
        <div className="upload-tips">
          <p>💡 Tip: Use Ctrl+V to paste files or text directly</p>
          <p>🗂️ {t('app.footer')}</p>
        </div>
      </div>
      
      {isDragOver && (
        <div className="drag-overlay">
          <div className="drag-content">
            <div className="drag-icon">📥</div>
            <h3>Drop files here to upload</h3>
          </div>
        </div>
      )}
    </div>
  );
};

export default UploadZone;