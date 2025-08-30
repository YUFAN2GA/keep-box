import React, { useState, useRef } from 'react';
import { useTranslation } from 'react-i18next';

interface OperationPanelProps {
  onFileUpload: (files: File[]) => void;
  onTextUpload: (text: string) => void;
}

const OperationPanel: React.FC<OperationPanelProps> = ({ onFileUpload, onTextUpload }) => {
  const { t } = useTranslation();
  const [textInput, setTextInput] = useState('');
  const [isDragOver, setIsDragOver] = useState(false);
  const fileInputRef = useRef<HTMLInputElement>(null);

  const handleTextSubmit = () => {
    if (textInput.trim()) {
      onTextUpload(textInput);
      setTextInput('');
    }
  };

  const handlePaste = (e: React.ClipboardEvent) => {
    const items = e.clipboardData.items;
    
    for (let i = 0; i < items.length; i++) {
      const item = items[i];
      
      // 处理图片粘贴
      if (item.type.indexOf('image') !== -1) {
        e.preventDefault();
        const file = item.getAsFile();
        if (file) {
          onFileUpload([file]);
          return;
        }
      }
    }
  };

  const handleFileSelect = (files: FileList | null) => {
    if (files && files.length > 0) {
      onFileUpload(Array.from(files));
      // 重置文件input以允许重复上传同一文件
      if (fileInputRef.current) {
        fileInputRef.current.value = '';
      }
    }
  };

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragOver(true);
  };

  const handleDragLeave = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragOver(false);
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragOver(false);
    const files = e.dataTransfer.files;
    handleFileSelect(files);
  };

  const handleFileButtonClick = () => {
    fileInputRef.current?.click();
  };

  return (
    <div className="operation-panel">
      <h2 className="operation-title">{t('operation.title')}</h2>
      
      {/* 文本粘贴区域 */}
      <div className="text-paste-section">
        <label htmlFor="text-input" className="text-paste-label">
          📝 {t('operation.pasteText')}
        </label>
        <textarea
          id="text-input"
          className="text-paste-input"
          value={textInput}
          onChange={(e) => setTextInput(e.target.value)}
          placeholder={t('operation.pasteTextPlaceholder')}
          onPaste={handlePaste}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
              handleTextSubmit();
            }
          }}
        />
        <div className="text-input-footer">
          <div className="character-count">
            {textInput.length} {t('operation.characters')}
          </div>
          <button
            className="paste-button"
            onClick={handleTextSubmit}
            disabled={!textInput.trim()}
          >
            {t('operation.submitText')}
          </button>
        </div>
      </div>

      {/* 文件上传区域 */}
      <div className="file-upload-section">
        <label className="file-upload-label">
          📎 {t('operation.uploadFile')}
        </label>
        <div
          className={`file-upload-area ${isDragOver ? 'drag-over' : ''}`}
          onDragOver={handleDragOver}
          onDragLeave={handleDragLeave}
          onDrop={handleDrop}
          onClick={handleFileButtonClick}
        >
          <div className="file-upload-icon">📁</div>
          <div className="file-upload-text">
            {t('operation.dragDropOrClick')}
          </div>
          <div className="file-upload-hint">
            {t('operation.supportedFormats')}
          </div>
        </div>
        <input
          ref={fileInputRef}
          type="file"
          className="file-input-hidden"
          multiple
          onChange={(e) => handleFileSelect(e.target.files)}
        />
      </div>
    </div>
  );
};

export default OperationPanel;