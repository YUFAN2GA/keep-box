import React, { useState } from 'react';
import './Uploader.css';

interface UploadedFile {
    name: string;
    url: string;
}

const Uploader: React.FC = () => {
    const [selectedFile, setSelectedFile] = useState<File | null>(null);
    const [text, setText] = useState('');
    const [uploading, setUploading] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [result, setResult] = useState<UploadedFile[] | null>(null);

    const handleFileChange = (event: React.ChangeEvent<HTMLInputElement>) => {
        if (event.target.files && event.target.files.length > 0) {
            setSelectedFile(event.target.files[0]);
            setResult(null);
            setError(null);
        }
    };

    const uploadData = async (dataToUpload: File) => {
        setUploading(true);
        setError(null);
        setResult(null);

        const formData = new FormData();
        formData.append('file', dataToUpload);

        try {
            // The proxy in package.json handles redirecting this to localhost:8000 in development
            const response = await fetch('/api/upload', {
                method: 'POST',
                body: formData,
            });

            if (!response.ok) {
                throw new Error(`Upload failed with status: ${response.status}`);
            }

            const data: UploadedFile[] = await response.json();
            setResult(data);
        } catch (err: any) {
            setError(err.message || 'An unknown error occurred.');
        } finally {
            setUploading(false);
        }
    };

    const handleFileUpload = () => {
        if (selectedFile) {
            uploadData(selectedFile);
        } else {
            setError('Please select a file first.');
        }
    };

    const handleTextPaste = () => {
        if (text.trim()) {
            const textFile = new File([text.trim()], "paste.txt", { type: "text/plain" });
            uploadData(textFile);
        } else {
            setError('Please enter some text to paste.');
        }
    };

    return (
        <div className="uploader-container">
            <div className="paste-section">
                <h2>Paste Text</h2>
                <textarea
                    value={text}
                    onChange={(e) => setText(e.target.value)}
                    placeholder="Paste your content here..."
                    rows={10}
                />
                <button onClick={handleTextPaste} disabled={uploading || !text.trim()}>
                    {uploading ? 'Pasting...' : 'Create Paste'}
                </button>
            </div>
            <h2>Or Upload a File</h2>
            <input type="file" onChange={handleFileChange} />
            <button onClick={handleFileUpload} disabled={uploading || !selectedFile}>
                {uploading ? 'Uploading...' : 'Upload File'}
            </button>
            {error && <p className="error">Error: {error}</p>}
            {result && result.length > 0 && (
                <div className="result">
                    <p>Success! URL: <a href={result[0].url} target="_blank" rel="noopener noreferrer">{result[0].url}</a></p>
                </div>
            )}
        </div>
    );
};

export default Uploader;