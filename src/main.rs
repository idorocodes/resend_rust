use resend_rs::types::CreateEmailBaseOptions; // To create the email content 
use resend_rs::{Resend, Result}; // Import the Resend Client Struct for sending emails and Result for handling error 


//This makes our main function async, rust doesn't allow it by default
#[tokio::main]

// The main function to send the email
async fn main() -> Result<()> {

    let resend = Resend::new("your api key"); // The resend variable stores the instance 
    // of the Resend struct with our api key passed  into it 

    let from = "Idorocodes🚀 <onboarding@resend.dev>"; // domain to send the email from, 
    //you will have to buy a new domain to use custom, resend provides this by default
    
    let to = ["idoroyen33@gmail.com"]; // reciever email, it can also be an array of emails for broadcasts
     
    let subject = "First Resend Email In Rust "; //subject of the email

    let email = CreateEmailBaseOptions::new(from, to, subject) // this creates an email 
    .with_html(r#"

        <!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Welcome to GhostLink</title>
  <style>
    body {
      font-family: Arial, sans-serif;
      background-color: #f4f4f7;
      margin: 0;
      padding: 0;
      color: #333;
    }
    .container {
      max-width: 600px;
      margin: 40px auto;
      background-color: #fff;
      padding: 20px;
      border-radius: 10px;
      box-shadow: 0 2px 8px rgba(0,0,0,0.1);
    }
    h1 {
      color: #2d2dff;
    }
    p {
      line-height: 1.5;
    }
    .button {
      display: inline-block;
      background-color: #2d2dff;
      color: #fff;
      padding: 12px 24px;
      border-radius: 6px;
      text-decoration: none;
      margin-top: 20px;
    }
    .footer {
      font-size: 12px;
      color: #888;
      margin-top: 30px;
      text-align: center;
    }
    .head{
        padding:0.5em;
        text-align:center;
        background-color: #2d2dff;
        color:white;
    }
  </style>
</head>
<body>
  <div class="container">
    <h1 class="head"> GHOSTLINK </h1>
    <h1>Welcome to GhostLink 🚀</h1>
    <p>Hey there,</p>
    <p>We’re thrilled to have you onboard. GhostLink makes connecting and messaging anonymous yet seamless.</p>
    <p>Click the button below to get started:</p>
    <a href="https://ghostlink.xyz/start" class="button">Get Started</a>
    <div class="footer">
      You’re receiving this email because you signed up for GhostLink.<br>
      &copy; 2025 GhostLink. All rights reserved.
    </div>
  </div>
</body>
</html>
 "#);

    let _email = resend.emails.send(email).await?;// send email 

    Ok(())  // Return Ok response if there are no errors
}


/* You cannot use your personal domain without verification.

Customize display name for branding.

Test first with one recipient before sending to multiple emails.

Free plan quota is limited (~50–100 emails/month). */