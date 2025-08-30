import React, { useState, useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import './SecretGate.css';

interface SecretGateProps {
  onValid: () => void;
}

const SecretGate: React.FC<SecretGateProps> = ({ onValid }) => {
  const { t } = useTranslation();
  const [answer, setAnswer] = useState('');
  const [isShaking, setIsShaking] = useState(false);
  const [attempts, setAttempts] = useState(0);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    
    if (answer.toLowerCase().trim() === 'yf') {
      // 保存验证状态到 sessionStorage
      sessionStorage.setItem('secretValidated', 'true');
      onValid();
    } else {
      setIsShaking(true);
      setAttempts(prev => prev + 1);
      setAnswer('');
      
      setTimeout(() => setIsShaking(false), 500);
    }
  };

  // 检查是否已经验证过
  useEffect(() => {
    if (sessionStorage.getItem('secretValidated') === 'true') {
      onValid();
    }
  }, [onValid]);

  return (
    <div className="secret-gate">
      <div className="secret-gate-bg">
        <div className="stars"></div>
        <div className="stars2"></div>
        <div className="stars3"></div>
      </div>
      
      <div className={`secret-gate-content ${isShaking ? 'shake' : ''}`}>
        <div className="secret-icon">🌟</div>
        <h1 className="secret-title">{t('secretGate.title')}</h1>
        <p className="secret-subtitle">{t('secretGate.subtitle')}</p>
        
        <form onSubmit={handleSubmit} className="secret-form">
          <div className="question-container">
            <input
              type="text"
              value={answer}
              onChange={(e) => setAnswer(e.target.value)}
              placeholder={t('secretGate.placeholder')}
              className="secret-input"
              autoComplete="off"
              maxLength={10}
            />
          </div>
          
          <button type="submit" className="secret-button">
            {t('secretGate.submitButton')} →
          </button>
          
          {attempts > 0 && (
            <p className="error-hint">
              {t('secretGate.invalidAnswer')}
            </p>
          )}
          
          {attempts >= 2 && (
            <p className="hint">
              {t('secretGate.hint')}
            </p>
          )}
        </form>
        
        <div className="secret-footer">
          <p>{t('app.footer')}</p>
        </div>
      </div>
    </div>
  );
};

export default SecretGate;