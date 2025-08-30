import React, { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ThemeProvider } from './contexts/ThemeContext';
import ErrorBoundary from './ErrorBoundary';
import SecretGate from './components/SecretGate';
import FileGrid from './components/FileGrid';
import OperationPanel from './components/OperationPanel';
import Settings from './components/Settings';
import { FileItem } from './types/FileItem';
import './App.css';

function AppContent() {
  const { t } = useTranslation();
  const [isValidated, setIsValidated] = useState(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  const [refreshTrigger, setRefreshTrigger] = useState(0);

  // Add global error handling
  React.useEffect(() => {
    const handleUnhandledError = (event: ErrorEvent) => {
      console.error('Unhandled error (might be "conflux error"):', event.error);
      console.error('Error message:', event.message);
      console.error('Error source:', event.filename, event.lineno, event.colno);
    };

    const handleUnhandledRejection = (event: PromiseRejectionEvent) => {
      console.error('Unhandled promise rejection (might be "conflux error"):', event.reason);
    };

    window.addEventListener('error', handleUnhandledError);
    window.addEventListener('unhandledrejection', handleUnhandledRejection);

    return () => {
      window.removeEventListener('error', handleUnhandledError);
      window.removeEventListener('unhandledrejection', handleUnhandledRejection);
    };
  }, []);

  const handleFileUpload = async (uploadedFiles: File[]) => {
    console.log('Uploading files:', uploadedFiles);
    
    for (const file of uploadedFiles) {
      const formData = new FormData();
      formData.append('file', file);
      
      try {
        console.log('Starting upload for:', file.name);
        const response = await fetch('/', {
          method: 'POST',
          body: formData,
          headers: {
            'Authorization': 'dev-token-123'
          },
        });
        
        console.log('Upload response status:', response.status);
        
        if (response.ok) {
          const result = await response.text();
          console.log('Upload success:', result);
          setRefreshTrigger(prev => prev + 1);
        } else {
          console.error('Upload failed with status:', response.status);
          const errorText = await response.text();
          console.error('Error response:', errorText);
        }
      } catch (error) {
        console.error('Upload failed with network error:', error);
        if (error instanceof TypeError && error.message.includes('fetch')) {
          console.error('This might be a CORS or network connectivity issue');
        }
      }
    }
  };

  const handleTextUpload = async (text: string) => {
    // TODO: 实现文本上传逻辑
    console.log('Uploading text:', text);
    
    const textFile = new File([text], 'paste.txt.sticky', { type: 'text/plain' });
    await handleFileUpload([textFile]);
  };

  const handleFileEdit = (file: FileItem) => {
    // TODO: 实现文件编辑功能
    console.log('Editing file:', file);
  };

  const handleFileDelete = async (fileId: string) => {
    console.log('Deleting file:', fileId);
    
    try {
      const response = await fetch(`/${fileId}`, {
        method: 'DELETE',
        headers: {
          'Authorization': 'dev-delete-token-123'
        },
      });
      
      console.log('Delete response status:', response.status);
      
      if (response.ok) {
        console.log('File deleted successfully');
        setRefreshTrigger(prev => prev + 1);
      } else {
        console.error('Delete failed with status:', response.status);
        const errorText = await response.text();
        console.error('Error response:', errorText);
      }
    } catch (error) {
      console.error('Delete failed with network error:', error);
    }
  };

  if (!isValidated) {
    return <SecretGate onValid={() => setIsValidated(true)} />;
  }

  return (
    <div className="app">
      <div className="app-background">
        <div className="stars"></div>
        <div className="stars2"></div>
        <div className="stars3"></div>
      </div>
      
      <header className="app-header">
        <div className="header-controls">
          <button 
            className="header-button"
            onClick={() => setIsSettingsOpen(true)}
            title="Settings"
          >
            ⚙️
          </button>
        </div>
        <div className="header-content">
          <div className="logo">
            <span className="logo-icon">🌟</span>
            <h1>{t('app.title')}</h1>
          </div>
          <p className="subtitle">{t('app.subtitle')}</p>
        </div>
      </header>

      <main className="app-main">
        <div className="main-content">
          <OperationPanel 
            onFileUpload={handleFileUpload}
            onTextUpload={handleTextUpload}
          />
          
          <div className="display-panel">
            <FileGrid 
              onEdit={handleFileEdit}
              onDelete={handleFileDelete}
              refreshTrigger={refreshTrigger}
            />
          </div>
        </div>
      </main>
      
      <footer className="app-footer">
        <p>{t('app.footer')}</p>
      </footer>
      
      <Settings 
        isOpen={isSettingsOpen} 
        onClose={() => setIsSettingsOpen(false)} 
      />
    </div>
  );
}

function App() {
  return (
    <ErrorBoundary>
      <ThemeProvider>
        <AppContent />
      </ThemeProvider>
    </ErrorBoundary>
  );
}

export default App;
